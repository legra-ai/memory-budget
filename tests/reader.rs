//! Published API of the reader types, which need no feature of the crate.

use memory_budget::reader::{LengthHint, MemoryBudget};

#[test]
fn a_budget_below_a_codecs_minimum_is_refused_with_both_sizes() {
    let minimum = MemoryBudget::new(512);
    let error = MemoryBudget::new(511).at_least(minimum).unwrap_err();
    assert_eq!(error.requested().bytes(), 511);
    assert_eq!(error.minimum(), minimum);
    assert_eq!(
        error.to_string(),
        "a memory budget of 511 bytes is below the minimum of 512 bytes"
    );
    assert_eq!(minimum.at_least(minimum), Ok(minimum));
}

#[test]
fn a_hinted_buffer_holds_the_source_and_one_byte_within_the_maximum() {
    let buffer = |length| LengthHint::new(length).input_buffer(4096);
    assert_eq!(buffer(0), 1);
    assert_eq!(buffer(4095), 4096);
    assert_eq!(buffer(4096), 4096);
    assert_eq!(buffer(u64::MAX), 4096);
    assert_eq!(LengthHint::new(u64::MAX).input_buffer(0), 0);
}
