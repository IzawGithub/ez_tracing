#![cfg_attr(doc, doc = include_str!("../README.md"))]
#![cfg_attr(
    doc,
    doc(test(attr(cfg_attr(coverage_nightly, feature(coverage_attribute)))))
)]
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

extern crate alloc;

pub(crate) mod common;
pub mod console;
pub mod errors;
pub mod filter;
pub mod testing;
// Re-export of Tokio [`tracing`]
pub use tracing;
