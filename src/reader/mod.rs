//! One reader's working memory: a budget and a length hint, shared by codecs.
//!
//! A codec accepts a [`MemoryBudget`] for the buffers it chooses to hold to
//! go faster, and divides it as suits its format. Each codec documents its
//! minimum, its division, and what the budget does not cover. The types
//! allocate nothing and need no feature of this crate, so a codec depends on
//! it with `default-features = false`.
//!
//! This is *not* the process-wide coordinator of the same name at the root
//! of the crate: a reader's budget is a plain number for one reader, and
//! nothing is reserved or measured.

mod budget;
mod length_hint;

pub use budget::{MemoryBudget, MemoryBudgetError};
pub use length_hint::LengthHint;
