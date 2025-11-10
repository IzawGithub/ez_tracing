pub mod guard;

use snafu::prelude::*;
use tracing::instrument;
use tracing_subscriber::{layer::SubscriberExt as _, prelude::*};

#[cfg(feature = "telemetry")]
use super::telemetry::Telemetry;
#[cfg(feature = "tokio")]
use super::tokio::Tokio;
use super::{
    common::Verbosity,
    console::Console,
    errors::{EErrorTracer, InitSubscriberSnafu},
    filter::{Filter, IterFilter as _},
    log_file::LogFile,
    tracer::guard::TracerGuard,
};

/// The main struct of the crate.
///
/// Enable the configuration of a global tracer.
///
/// ## Examples
///
/// ```
/// # use ez_tracing::errors::EErrorTracer;
/// #[cfg(feature = "telemetry")]
/// use ez_tracing::telemetry::Telemetry;
/// #[cfg(feature = "tokio")]
/// use ez_tracing::tokio::Tokio;
/// use ez_tracing::{
///     console::{Console, Verbosity},
///     filter::Filter,
///     log_file::{LogFile, Rotation},
///     tracer::Tracer,
/// };
///
/// # #[snafu::report]
/// # fn main() -> Result<(), EErrorTracer> {
/// Tracer {
///     console: Console {
///         verbosity: Verbosity::Warn,
///     },
///     filters: vec![Filter {
///         crate_name: "noisy_crate".to_owned(),
///         verbosity: Verbosity::Off,
///     }],
///     log_file: Some(LogFile {
///         folder: std::path::PathBuf::from("./logs"),
///         name: "ez_tracing".to_owned(),
///         max_files: 7,
///         rotation: Rotation::Never,
///         verbosity: Verbosity::Trace,
///     }),
///     #[cfg(feature = "telemetry")]
///     telemetry: Some(Telemetry {
///         auth_header: None,
///         enable_logger: true,
///         enable_metric: true,
///         enable_tracer: true,
///         url_server: url::Url::parse("http://localhost").unwrap(),
///         service_name: "service".to_owned(),
///     }),
///     #[cfg(feature = "tokio")]
///     tokio: Some(Tokio::default()),
/// };
///
/// // Builder syntax, using the `bon` feature
/// #[cfg(feature = "bon")]
/// let tracer_builder = Tracer::builder()
///     .console(Console::builder().verbosity(Verbosity::Warn).build())
///     .filters(vec![
///         Filter::builder()
///             .crate_name("noisy_crate")
///             .verbosity(Verbosity::Off)
///             .build(),
///     ])
///     .log_file(
///         LogFile::builder()
///             .folder("./logs")
///             .name("ez_tracing")
///             .max_files(7)
///             .rotation(Rotation::Never)
///             .verbosity(Verbosity::Trace)
///             .build(),
///     );
/// #[cfg(all(feature = "bon", feature = "telemetry"))]
/// let tracer_builder = tracer_builder.telemetry(
///     Telemetry::builder()
///         .maybe_auth_header(None)
///         .enable_logger(true)
///         .enable_metric(true)
///         .enable_tracer(true)
///         .url_server("http://localhost")?
///         .service_name("service")
///         .build(),
/// );
/// #[cfg(all(feature = "bon", feature = "tokio"))]
/// let tracer_builder = tracer_builder.tokio(Tokio::default());
///
/// #[cfg(feature = "bon")]
/// tracer_builder.build();
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default, Eq, PartialEq)]
#[cfg_attr(
    feature = "bon",
    derive(bon::Builder),
    builder(on(_, setters(doc(default(skip)))))
)]
#[cfg_attr(feature = "clap", derive(clap::Args))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Tracer {
    /// Options to configure tracing to the console.
    ///
    /// Default to enabled, with [`Console`] own default.
    #[cfg_attr(feature = "bon", builder(default))]
    #[cfg_attr(feature = "clap", command(flatten))]
    #[cfg_attr(feature = "serde", serde(default))]
    pub console: Console,
    /// Control crate specific trace level.
    ///
    /// Default to empty.
    #[cfg_attr(feature = "bon", builder(default))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "clap", clap(skip))]
    pub filters: Vec<Filter>,
    /// Options to configure tracing to a file.
    #[cfg_attr(all(feature = "clap", not(feature = "clap-log-file")), clap(skip))]
    #[cfg_attr(feature = "clap-log-file", clap(flatten))]
    pub log_file: Option<LogFile>,
    /// If the `telemetry` feature is enabled:
    ///   - Options to configure the [`Opentelemetry`](`opentelemetry`)
    ///     compatible server.
    #[cfg(feature = "telemetry")]
    #[cfg_attr(feature = "clap", clap(skip))]
    pub telemetry: Option<Telemetry>,
    /// If the `tokio` feature is enabled:
    ///   - Enable the [Tokio console](`console_subscriber`)
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "clap", clap(flatten))]
    pub tokio: Option<Tokio>,
}

impl Tracer {
    /// Setup the tracing layer that enable logging the application.
    ///
    /// This start the global tracer, and enables different layer:
    ///   - [`Console`]: Using the
    ///     [`create_std_layer`](`Console::create_std_layer`) method.
    ///   - [`File`](LogFile): If `log_file` is set, using the
    ///     [`create_file_layer`](`LogFile::try_create_file_layer`) method.
    ///   - [`Filter`]: Change the tracing level of specific crates.
    ///   - If the `tokio` feature is enabled:
    ///     - [`Tokio`]: If `tokio` is set, enable the [`Tokio
    ///       console`](console_subscriber::ConsoleLayer) layer.
    ///   - If the `telemetry` feature is enabled:
    ///     - [`Telemetry`]: If `telemetry` is set, configure an
    ///       [`OpenTelemetry`](opentelemetry) compatible server.
    ///
    /// You need to keep the [`TracerGuard`] result value alive for the entire
    /// duration of the program, to make sure that traces aren't dropped on
    /// crash or exit. To do this, you can initialize [`Tracer`] in `main()`,
    /// and keep the value in a `_guard` variable.
    ///
    /// If you want to get programmatic access to traces, you can use the
    /// [`Testing`](crate::testing::Testing) struct.
    ///
    /// ## Errors
    ///
    /// There are multiple potential [`EErrorTracer`] that can happen.
    /// You can see an example on how to handle them in the
    /// `tests/error_handling.rs` file.
    #[instrument(
        ret(level = tracing::Level::TRACE),
        err(level = tracing::Level::WARN),
    )]
    #[inline]
    pub fn try_setup_tracer(&self) -> Result<TracerGuard, EErrorTracer> {
        let (guard, registry) = self.create_tracer()?;

        registry
            .try_init()
            .with_context(|_| InitSubscriberSnafu)
            .inspect(|&()| {
                TranslateLogger::info_success_tracer(self);
                tracing::trace!("{self:?}");
            })
            .map(|()| guard)
    }

    /// Aggregates the different layers, and return a single
    /// [`tracing::Subscriber`] with it's guard that can be used for a function,
    /// or in our case, to initiate the global subscriber.
    pub(crate) fn create_tracer(
        &self,
    ) -> Result<(TracerGuard, impl tracing::Subscriber), EErrorTracer> {
        let mut guard = TracerGuard::default();

        let std_layer = self.console.create_std_layer();
        let filter_layer = self.filters.iter().create_filter_layer();
        let file_layer = self
            .log_file
            .as_ref()
            .map(|log_file| log_file.try_create_file_layer())
            .transpose()?
            .map(|(file_layer, file_guard)| {
                guard.file_guard = Some(file_guard);
                file_layer
            });

        let registry = tracing_subscriber::registry()
            .with(std_layer)
            .with(file_layer)
            .with(filter_layer);

        #[cfg(feature = "tokio")]
        let registry = {
            let console_layer = self.tokio.as_ref().map(Tokio::create_console_layer);
            registry.with(console_layer)
        };

        #[cfg(feature = "telemetry")]
        let registry = {
            let logger_layer = self
                .telemetry
                .as_ref()
                .map(Telemetry::try_create_logger)
                .transpose()
                .inspect(|_| TranslateLogger::debug_setup_telemetry_logger())?;
            let metrics_layer = self
                .telemetry
                .as_ref()
                .map(Telemetry::try_create_metrics)
                .transpose()
                .inspect(|_| TranslateLogger::debug_setup_telemetry_metrics())?;
            let tracer_layer = self
                .telemetry
                .as_ref()
                .map(Telemetry::try_create_tracer)
                .transpose()
                .inspect(|_| TranslateLogger::debug_setup_telemetry_tracer())?;

            registry
                .with(logger_layer)
                .with(metrics_layer)
                .with(tracer_layer)
        };

        Ok((guard, registry))
    }
}

struct TranslateLogger;
#[cfg_attr(test, mutants::skip)]
impl TranslateLogger {
    fn info_success_tracer(tracer: &Tracer) {
        tracing::info!(
            "Finished setting up tracer:
                Console log level: '{console_verbosity}'.
                File log level: '{file_verbosity}'.",
            console_verbosity = tracer.console.verbosity,
            file_verbosity = tracer
                .log_file
                .as_ref()
                .map_or_else(|| Verbosity::Off, |log_file| log_file.verbosity)
        );
    }

    #[cfg(feature = "telemetry")]
    fn debug_setup_telemetry_logger() {
        tracing::debug!("Enabled telemetry span layer.");
    }

    #[cfg(feature = "telemetry")]
    fn debug_setup_telemetry_tracer() {
        tracing::debug!("Enabled telemetry tracer layer.");
    }

    #[cfg(feature = "telemetry")]
    fn debug_setup_telemetry_metrics() {
        tracing::debug!("Enabled telemetry metrics layer.");
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[cfg(feature = "clap")]
    #[test]
    fn clap() {
        use clap::CommandFactory as _;

        #[derive(clap::Parser)]
        struct Command {
            #[command(flatten)]
            pub tracer: Tracer,
        }

        Command::command().debug_assert();
    }
}
