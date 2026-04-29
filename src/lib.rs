#![cfg_attr(doc, doc = include_str!("../README.md"))]
#![cfg_attr(
    doc,
    doc(test(attr(cfg_attr(coverage_nightly, feature(coverage_attribute)))))
)]
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

extern crate alloc;

pub mod console;
pub mod filter;
#[cfg(feature = "log_file")]
pub mod log_file;
pub(crate) mod macros;
#[cfg(feature = "telemetry")]
pub mod telemetry;
pub mod testing;
#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests;
#[cfg(feature = "tokio")]
pub mod tokio;
pub mod tracer;

use core::fmt;

// Re-export of Tokio [`tracing`]
pub use tracing;
use tracing::level_filters::LevelFilter as TracingFilter;

/// Defines the different level of verbosity for traces.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(
    feature = "clap",
    derive(clap::ValueEnum),
    clap(rename_all = "verbatim")
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum Verbosity {
    Off,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl fmt::Display for Verbosity {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Off => write!(f, "Off"),
            Self::Error => write!(f, "Error"),
            Self::Warn => write!(f, "Warn"),
            Self::Info => write!(f, "Info"),
            Self::Debug => write!(f, "Debug"),
            Self::Trace => write!(f, "Trace"),
        }
    }
}

/// Vendored version of [clap_verbosity_flag](https://github.com/clap-rs/clap-verbosity-flag)
/// [`VerbosityFilter`] struct.
///
/// This removes a transitive dependency on Clap.
impl From<Verbosity> for TracingFilter {
    #[inline]
    fn from(level: Verbosity) -> Self {
        match level {
            Verbosity::Off => Self::OFF,
            Verbosity::Error => Self::ERROR,
            Verbosity::Warn => Self::WARN,
            Verbosity::Info => Self::INFO,
            Verbosity::Debug => Self::DEBUG,
            Verbosity::Trace => Self::TRACE,
        }
    }
}
