//! The expected length of a source.

/// The bytes a source is expected to deliver, such as a file's length.
///
/// A hint sizes buffers only. A wrong one costs speed, or memory within the
/// budget: it neither ends nor limits the document.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LengthHint(u64);

impl LengthHint {
    /// A source expected to deliver `bytes`.
    #[must_use]
    pub const fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    /// The expected bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }

    /// The input buffer that reads the source at once, at most `max` bytes.
    ///
    /// It is one byte longer than the source, so that reading all of it does
    /// not look like a source with more to give.
    ///
    /// ```
    /// use memory_budget::reader::LengthHint;
    ///
    /// assert_eq!(LengthHint::new(2000).input_buffer(4096), 2001);
    /// assert_eq!(LengthHint::new(1 << 40).input_buffer(4096), 4096);
    /// ```
    #[must_use]
    pub const fn input_buffer(self, max: usize) -> usize {
        // `usize` has at most 64 bits on every supported target.
        if self.0 < max as u64 {
            self.0 as usize + 1
        } else {
            max
        }
    }
}
