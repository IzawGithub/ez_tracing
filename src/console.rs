use core::fmt::Debug;
use std::io;

use tracing::level_filters::LevelFilter;
use tracing_subscriber::{
    Layer as _,
    fmt::{self, writer::MakeWriterExt as _},
    registry::LookupSpan,
};

use crate::Verbosity;

/// ## Examples
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "bon", derive(bon::Builder))]
#[cfg_attr(feature = "clap", derive(clap::Args))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Console {
    /// Level at which to log traces in the console.
    ///
    /// Default to [`Warn`](Verbosity::Warn), but can be changed using the
    /// `verbosity-*` features.
    #[cfg_attr(
        feature = "clap",
        arg(
            short,
            default_value_t = Console::default_verbosity(),
            // Blocked by https://github.com/clap-rs/clap/issues/3912
            // I've tried #[repr(u8)] but that doesn't work too
            // action = clap::ArgAction::Count
        )
    )]
    #[cfg_attr(feature = "serde", serde(default = "Console::default_verbosity"))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<Verbosity>"))]
    pub verbosity: Verbosity,
}

impl Default for Console {
    #[inline]
    fn default() -> Self {
        Self {
            verbosity: Self::default_verbosity(),
        }
    }
}

impl Console {
    cfg_select! {
        feature = "verbosity-off" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Off
            }
        } feature = "verbosity-error" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Error
            }
        } feature = "verbosity-warn" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Warn
            }
        } feature = "verbosity-info" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Info
            }
        } feature = "verbosity-debug" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Debug
            }
        } feature = "verbosity-trace" => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Trace
            }
        } _ => {
            const fn default_verbosity() -> Verbosity {
                Verbosity::Warn
            }
        }
    }

    /// Create a layer that logs to the console.
    ///
    /// Every message that is under [`Level::Warn`] goes to [`io::stdout`], and
    /// every message equal or over goes to [`io::stderr`].
    pub(crate) fn create_std_layer<S>(&self) -> impl tracing_subscriber::Layer<S>
    where
        S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    {
        fmt::layer()
            .with_writer(
                io::stderr
                    .with_max_level(tracing::Level::WARN)
                    .or_else(io::stdout.with_min_level(tracing::Level::INFO)),
            )
            .pretty()
            .with_file(false)
            // Doesn't work... https://github.com/tokio-rs/tracing/issues/3094
            // .map_fmt_fields(MakeExt::debug_alt)
            .with_filter(Into::<LevelFilter>::into(self.verbosity))
    }
}
