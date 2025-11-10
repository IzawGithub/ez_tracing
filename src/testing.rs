//! A fixture for tests that need the output of logs.
//!
//! Useful for snapshot testing traces.

#[cfg(test)]
pub(crate) mod constants;

use alloc::sync::Arc;
use std::{
    io,
    sync::{Mutex, PoisonError},
};

use tracing::{level_filters::LevelFilter, subscriber};
use tracing_subscriber::{
    Layer as _,
    fmt::{self, MakeWriter},
    layer::SubscriberExt as _,
    registry::LookupSpan,
};

pub use crate::common::Verbosity;
use crate::filter::{Filter, IterFilter as _};

#[derive(Debug, Default)]
struct BufferWritter(Arc<Mutex<Vec<u8>>>);

impl io::Write for BufferWritter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .map_err(|_poison| io::ErrorKind::Other)?
            .write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0
            .lock()
            .map_err(|_poison| io::ErrorKind::Other)?
            .flush()
    }
}

impl MakeWriter<'_> for BufferWritter {
    type Writer = Self;

    fn make_writer(&self) -> Self::Writer {
        Self(Arc::clone(&self.0))
    }
}

/// Enable programmatic access to the trace of a function.
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "bon",
    derive(bon::Builder),
    builder(on(_, setters(doc(default(skip)))))
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Testing {
    /// Control crate specific trace level.
    ///
    /// Default to empty.
    #[cfg_attr(feature = "bon", builder(default))]
    #[cfg_attr(feature = "serde", serde(default))]
    pub filters: Vec<Filter>,
    /// Control global trace level.
    ///
    /// Default to [`Verbosity::Trace`].
    #[cfg_attr(feature = "bon", builder(default = Testing::default_verbosity()))]
    pub verbosity: Verbosity,
}

impl Default for Testing {
    #[inline]
    fn default() -> Self {
        Self {
            filters: Vec::default(),
            verbosity: Self::default_verbosity(),
        }
    }
}

impl Testing {
    /// Execute a function and return what was traced during it's execution.
    #[must_use]
    #[inline]
    pub fn trace_function<Function: Fn()>(&self, function: Function) -> Box<[String]> {
        let buffer = BufferWritter::default();

        let testing_layer = self.create_testing_layer(&buffer);
        let filter_layer = self.filters.iter().create_filter_layer();

        let subscriber = tracing_subscriber::registry()
            .with(testing_layer)
            .with(filter_layer);

        subscriber::with_default(subscriber, function);

        String::from_utf8_lossy(&buffer.0.lock().unwrap_or_else(PoisonError::into_inner))
            .to_string()
            .lines()
            .map(str::trim)
            .map(|line| format!("{line}\n"))
            .collect::<Box<_>>()
    }

    #[must_use]
    fn create_testing_layer<S>(&self, buffer: &BufferWritter) -> impl tracing_subscriber::Layer<S>
    where
        S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    {
        fmt::layer()
            .with_writer(buffer.make_writer())
            .without_time()
            .with_level(true)
            .with_ansi(false)
            .with_filter(Into::<LevelFilter>::into(self.verbosity))
    }

    const fn default_verbosity() -> Verbosity {
        Verbosity::Trace
    }
}
