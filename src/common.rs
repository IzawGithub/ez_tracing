use core::fmt;

use tracing::level_filters::LevelFilter as TracingFilter;
use tracing_appender::rolling::Rotation as TracingRotation;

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

/// Newtype for [`TracingRotation`] for de/serialization support.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(
    feature = "clap",
    derive(clap::ValueEnum),
    clap(rename_all = "verbatim")
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub enum Rotation {
    Minutely,
    Hourly,
    Daily,
    Never,
}

impl fmt::Display for Rotation {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Minutely => write!(f, "Minutely"),
            Self::Hourly => write!(f, "Hourly"),
            Self::Daily => write!(f, "Daily"),
            Self::Never => write!(f, "Never"),
        }
    }
}

impl From<Rotation> for TracingRotation {
    #[inline]
    fn from(rotation: Rotation) -> Self {
        match rotation {
            Rotation::Minutely => Self::MINUTELY,
            Rotation::Hourly => Self::HOURLY,
            Rotation::Daily => Self::DAILY,
            Rotation::Never => Self::NEVER,
        }
    }
}
