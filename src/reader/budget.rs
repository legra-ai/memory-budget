//! The bytes one reader may hold in its working buffers.

use std::fmt;

/// The bytes one reader may hold in its working buffers.
///
/// The budget is *not* a cap on the reader's whole heap. It covers what the
/// reader chooses to hold to go faster; what a document forces it to hold
/// comes on top, under the codec's own limits.
///
/// One budget can be given to readers of different formats. A codec states
/// the least it can work with, and refuses a smaller budget with
/// [`MemoryBudget::at_least`].
///
/// ```
/// use memory_budget::reader::{MemoryBudget, MemoryBudgetError};
///
/// const MINIMUM: MemoryBudget = MemoryBudget::new(512);
///
/// fn accept(budget: MemoryBudget) -> Result<MemoryBudget, MemoryBudgetError> {
///     budget.at_least(MINIMUM)
/// }
///
/// assert_eq!(accept(MemoryBudget::new(4096)).unwrap().bytes(), 4096);
/// assert!(accept(MemoryBudget::new(511)).is_err());
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct MemoryBudget(usize);

impl MemoryBudget {
    /// A budget of `bytes`. Whether it is enough is for the codec to say.
    #[must_use]
    pub const fn new(bytes: usize) -> Self {
        Self(bytes)
    }

    /// The budgeted bytes.
    #[must_use]
    pub const fn bytes(self) -> usize {
        self.0
    }

    /// This budget, refused when it is below the `minimum` of a codec.
    ///
    /// # Errors
    ///
    /// [`MemoryBudgetError`] with both sizes.
    pub const fn at_least(self, minimum: Self) -> Result<Self, MemoryBudgetError> {
        if self.0 < minimum.0 {
            return Err(MemoryBudgetError {
                requested: self,
                minimum,
            });
        }
        Ok(self)
    }
}

/// A budget below the minimum of the codec it was given to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryBudgetError {
    requested: MemoryBudget,
    minimum: MemoryBudget,
}

impl MemoryBudgetError {
    /// The refused budget.
    #[must_use]
    pub const fn requested(self) -> MemoryBudget {
        self.requested
    }

    /// The least the codec accepts.
    #[must_use]
    pub const fn minimum(self) -> MemoryBudget {
        self.minimum
    }
}

impl fmt::Display for MemoryBudgetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a memory budget of {} bytes is below the minimum of {} bytes",
            self.requested.0, self.minimum.0,
        )
    }
}

impl std::error::Error for MemoryBudgetError {}
