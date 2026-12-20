#![cfg_attr(feature = "process", doc = include_str!("../README.md"))]
#![cfg_attr(
    not(feature = "process"),
    doc = "A memory budget and length hint for one reader; see [`reader`]."
)]

#[cfg(feature = "process")]
mod budget;
#[cfg(feature = "process")]
mod config;
#[cfg(feature = "process")]
mod footprint;
#[cfg(all(test, feature = "process"))]
mod footprint_tests;
#[cfg(feature = "heap-profiling")]
mod heap_profile;
#[cfg(feature = "process")]
mod jemalloc;
#[cfg(feature = "process")]
mod lease;
#[cfg(feature = "process")]
pub mod policy;
pub mod reader;
#[cfg(feature = "process")]
mod reporter;
#[cfg(feature = "process")]
mod reservation_error;
#[cfg(feature = "process")]
mod resizable;
#[cfg(feature = "process")]
mod rss;

#[cfg(feature = "process")]
pub use budget::{BudgetSnapshot, CacheSnapshot, MemoryBudget, ReporterSnapshot};
#[cfg(feature = "process")]
pub use config::BudgetConfig;
#[cfg(feature = "jemalloc")]
pub use jemalloc::SystemJemallocStats;
#[cfg(feature = "process")]
pub use jemalloc::{JemallocStats, JemallocStatsSource, NoJemallocStats};
#[cfg(feature = "process")]
pub use lease::LeaseGuard;
#[cfg(feature = "process")]
pub use reporter::{AtomicReporter, GaugeGuard, MemoryGauge, NonCacheReporter};
#[cfg(feature = "process")]
pub use reservation_error::ReservationError;
#[cfg(feature = "process")]
pub use resizable::{Resizable, ResizableStats};
#[cfg(feature = "process")]
pub use rss::{RssSource, SystemRss};

#[cfg(all(test, feature = "process"))]
mod tests;

#[cfg(all(test, feature = "process"))]
mod reservation_tests;

#[cfg(all(test, feature = "process"))]
mod measurement_tests;
