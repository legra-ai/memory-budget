# One memory budget for many readers

**Status: proposal, for review. Nothing here is implemented.**

A program that reads very many files gives each reader a `MemoryBudget`. That
budget limits one reader. This proposal limits all readers together: a pool
that every reader takes its budget from, and gives it back to.

## Recommendation

Build a small `ReaderPool` in this crate, beside sort-governor and not in it.

- A pool has a fixed number of **places** and a number of **extra** bytes.
- Each place always comes with a small **floor**, so an admitted reader never
  waits for memory.
- A reader waits for a place, first come, first served. It then takes what it
  wants of the extra bytes that are free at that moment, without waiting.
- What it got is its lease. The lease never grows.

```text
pool bytes = places × floor + extra
lease      = floor + min(wanted − floor, extra that is free, most per reader − floor)
```

## Interface

```rust,ignore
let pool = ReaderPool::try_new(PoolConfig {
    places: NonZeroUsize::new(8).unwrap(),
    floor: MemoryBudget::new(16 * 1024),
    most_per_reader: MemoryBudget::new(64 * 1024),
    total: MemoryBudget::new(512 * 1024),
})?;

// Waits for a place. Nothing is open yet.
let lease = pool.acquire(Some(LengthHint::new(length))).await;
let file = AsyncFile::open(&path).await?;
let config = config.with_memory_budget(lease.budget())?;
```

- `try_new` refuses a total below `places × floor`, and a floor above the most
  per reader.
- Without a length, a reader wants the most per reader. With one, it wants the
  length plus one byte, within the floor and that maximum.
- The pool is an ordinary value that the program hands to its workers. There is
  no global pool.
- Two Tokio semaphores are enough: one for places, whose queue is first in,
  first out, and one for extra bytes, on which only `try_acquire_many` is ever
  called. This would be a feature `reader-pool`; the `reader` module keeps no
  dependencies.

## The rules, and why

### One lease per reader, whole, before the file is opened

A reader that holds memory and waits for more can deadlock with another one
that does the same. Here a waiting reader holds nothing: no lease, no buffer,
no open file. So a queue of 10 000 files costs 10 000 waiters, not 10 000 file
descriptors.

A reader that needs another file while it reads, such as an `owl:imports`
target, must not acquire a second lease while it holds the first. If every
place were held by such a reader, none could go on. It finishes the document
and then reads the imports, or it reads the import within its own lease.
`acquire` cannot detect the mistake, because a lease does not know its task.

### A guaranteed floor

The floor belongs to the place, so it is there however much the others hold.
It must satisfy the largest minimum of the codecs in use. These differ per
codec and each codec publishes its own. `with_memory_budget` returns an error
if the floor is too small; the program should check that once, when it makes
the pool, not on the first file.

### First come, first served

Only places are queued for. A large request at the head of the queue does not
hold up the small ones behind it, because it waits for the same thing they do:
one place. Whoever is admitted first also has the first choice of extra bytes.

The cost is that a reader may be admitted with only its floor while a moment
later there would have been more. It then reads its file more slowly, but
starts at once.

### A huge file among many tiny ones

- The huge file takes one place and at most `most_per_reader`. The other places
  keep their floors, so tiny files continue beside it.
- It never holds more than one place, so it cannot starve the queue. With one
  place there is no such guarantee: everything waits until it ends.
- If it arrives when the extra is taken, it keeps its small lease to the end.
  Setting `total` to `places × most_per_reader` avoids that: the pool then
  only counts places. For 8 places of 64 KiB that is 512 KiB, which is usually
  affordable, and is the default I propose.
- More than 64 KiB for one reader is not worth much, and 16 KiB already brings
  most of the gain. Time for one large file through `tokio::fs`, relative to
  each codec's default budget, on hosted runners:

  | Codec | Default | 16 KiB | 64 KiB | 256 KiB |
  | --- | ---: | ---: | ---: | ---: |
  | rdf-line-codec | 1 KiB | 0.27 | 0.24 | 0.23 |
  | rdf-turtle-codec | 2 KiB | 0.56 | 0.52 | 0.51 |
  | rdf-jsonld-codec | 2 KiB | 0.81 | 0.78 | |
  | rdf-xml-codec | 12 KiB | 0.81 | 0.63 | |

  At 64 KiB rdf-rdfa-codec takes 0.93 to 0.96 of its default's time, the
  functional, Manchester and XML OWL codecs 0.86 to 0.92, and owl-json-codec
  has 64 KiB as its default.
- For a tiny file the budget matters less than reading it whole and parsing it
  from memory, which takes 0.39 (line) to 0.65 (OWL) of the time. That content
  must then be counted; see below.

### Reused buffers

`ReaderBuffers` hold memory between two files. Without a rule they would be
memory that no lease covers. A worker therefore keeps its lease together with
its buffers and asks to use them again:

- `lease.renew(hint)` keeps the lease if nobody is waiting for a place and it
  is large enough for the next file.
- Otherwise it gives the lease back and joins the end of the queue. The worker
  must drop its buffers first, or trim them to nothing.

With as many workers as places nobody ever waits, and every worker reuses its
buffers for the whole run.

### Cancellation

- Dropping a waiting `acquire` leaves the queue and holds nothing.
- Dropping a lease returns its bytes. This also covers a reader that fails and
  a task that is aborted, if the lease is dropped after the reader. A wrapper
  that owns both in that order makes this hard to get wrong.
- One read may outlive its lease. When a task is dropped during a file read,
  the operating system call cannot be stopped, and its buffer lives until the
  call returns. That is at most one read per cancelled reader.

## Together with sort-governor

A reader often feeds a sort. Both hold memory at the same time, so the question
is whether they can wait for each other.

They cannot, as sort-governor works today (0.4.19):

- `push_with_size` never waits for memory. A reservation that does not fit
  returns `SorterError::MemoryBudget`.
- It may wait for the disk and for a file permit. Permits are held for one file
  operation, never while a consumer or a producer is waited for, so they come
  free without help from any reader.

Two rules keep it that way:

1. Take the reader's lease before `submit`. The other order holds a started sort
   while waiting for a place.
2. Do not acquire a reader lease inside the loop that drains a sort's output if
   a reader that holds a lease waits for that loop.

If sort-governor ever starts to wait for memory, this section must be
reconsidered first.

The two must also not spend the same bytes twice. In a process with the
coordinator of this crate, the pool takes one `try_lease(total)` when it is
made. Sort-governor then sees a smaller target through `MemoryPressure`. The
sum becomes too careful rather than too large: reader buffers that are in use
count in the pool's lease and again in the resident bytes that the pressure
source may report.

### Why not in sort-governor

| | sort-governor | reader pool |
| --- | --- | --- |
| Memory need | unknown, grows with the rows | known before the start |
| When it does not fit | spill to disk, or refuse | wait for a place |
| Unit of reservation | every row, frame and buffer | one per reader |
| Dependencies | file system, temporary files, CBOR | none beyond a semaphore |

A program that only reads files should not depend on a sort engine, and waiting
inside sort-governor would break the property that makes the combination safe.
This crate already owns the budget type, the leases and the process total, and
does not depend on sort-governor.

## What the budget cannot cover

The pool limits what readers choose to hold, not what documents make them hold.
On top of it come:

- a token, XML event, record or JSON value longer than the buffer, up to the
  codec's own limit for it. With 128 KiB per event and 8 readers that alone is
  1 MiB, twice the proposed pool;
- open elements, prefixes, contexts, entities and `rdf:ID` values;
- the file layer: `tokio::fs::File` keeps a buffer of its own, as large as the
  read asked for, which about doubles the input buffer;
- a small file read whole before it is parsed: its content must be counted by
  the program, for example by treating it as the reader's lease;
- everything made of the results: triples, graphs, and the rows of a sort;
- allocator overhead and fragmentation.

A limit for the whole process still needs the coordinator, which measures.

## Tests to require

- At no time do the leases add up to more than the total, under random arrival,
  failure and cancellation.
- Readers are admitted in the order in which they asked.
- With one huge file that never ends, all tiny files complete.
- A dropped waiter and an aborted reader leave the pool as it was.
- Readers that feed spilling sorts complete with one place and one file permit.
- 10 000 tiny files with one huge file take no more time than without a pool.

## Questions for the owner

1. **Is a pool needed at all?** With `total = places × most_per_reader` it is a
   limit on the number of open readers, which a plain semaphore gives. The pool
   earns its place only where memory is too scarce for that, or where the reader
   total must appear in the process budget. I would build it when the first
   program needs that.
2. **May a lease grow without waiting?** A huge file admitted at a busy moment
   could take free extra bytes later, only if nobody is queued. That is free of
   deadlock, but contradicts "never extended" in its simple form. I propose not
   to do it at first.
3. **Who chooses the numbers?** I propose places from the number of workers,
   a floor of 16 KiB and at most 64 KiB, all to be set by the program and none
   by an environment variable.
4. **Is refusing nested leases by documentation enough**, or should a lease be
   needed to open an imported file, so that the type system prevents a second
   `acquire`?
