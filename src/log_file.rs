pub mod errors;

use std::path::{Path, PathBuf};

use snafu::prelude::*;
use tracing::level_filters::LevelFilter;
use tracing_appender::{
    non_blocking::{NonBlockingBuilder, WorkerGuard},
    rolling::{Builder as RollingBuilder, Rotation as TracingRotation},
};
use tracing_subscriber::{Layer as _, fmt, registry::LookupSpan};

use super::log_file::errors::{EErrorLogFile, RollingFileSnafu};
pub use crate::common::{Rotation, Verbosity};

/// Configure how to log to 1 or multiple files.
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "bon",
    derive(bon::Builder),
    builder(on(_, setters(doc(default(skip)))))
)]
#[cfg_attr(feature = "clap", derive(clap::Args), group(requires = "name"))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct LogFile {
    /// Folder in which the log files will be stored.
    ///
    /// Default to `$XDG_STATE_HOME`, or `./logs` if it doesn't exist.
    #[cfg_attr(feature = "bon", builder(into, default = LogFile::default_folder()))]
    #[cfg_attr(feature = "clap", arg(long = "log-folder", default_value = "./logs",))]
    #[cfg_attr(feature = "serde", serde(default = "LogFile::default_folder"))]
    pub folder: PathBuf,
    /// Name to use for the log files.
    ///
    /// Default to `tracing`.
    #[cfg_attr(feature = "bon", builder(into, default = LogFile::default_name()))]
    #[cfg_attr(feature = "clap", arg(long = "log-name", required = false))]
    pub name: String,
    /// Max number of log files to keep. \
    /// Only apply if [`Self::rotation`] is not equal to [`Rotation::NEVER`].
    ///
    /// Default to `7`.
    #[cfg_attr(feature = "bon", builder(default = LogFile::default_max_files()))]
    #[cfg_attr(
        feature = "clap",
        arg(
            long = "log-max-files",
            default_value_t = Self::default_max_files()
        )
    )]
    #[cfg_attr(feature = "serde", serde(default = "LogFile::default_max_files"))]
    pub max_files: usize,
    /// When to roll a file.
    ///
    /// Default to `Never`.
    #[cfg_attr(feature = "bon", builder(default = LogFile::default_rotation()))]
    #[cfg_attr(
        feature = "clap",
        arg(
            long = "log-file-rotation",
            default_value_t = Self::default_rotation()
        )
    )]
    #[cfg_attr(feature = "serde", serde(default = "LogFile::default_rotation"))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<Rotation>"))]
    pub rotation: Rotation,
    /// Level at which the logs are stored in the files.
    ///
    /// Default to `Debug`.
    #[cfg_attr(feature = "bon", builder(default = LogFile::default_verbosity()))]
    #[cfg_attr(
        feature = "clap",
        arg(
            name = "log-verbosity",
            long = "log-verbosity",
            default_value_t = Self::default_verbosity()
        )
    )]
    #[cfg_attr(feature = "serde", serde(default = "LogFile::default_verbosity"))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<Verbosity>"))]
    pub verbosity: Verbosity,
}

impl Default for LogFile {
    #[inline]
    fn default() -> Self {
        Self {
            folder: Self::default_folder(),
            name: Self::default_name().to_owned(),
            max_files: Self::default_max_files(),
            rotation: Self::default_rotation(),
            verbosity: Self::default_verbosity(),
        }
    }
}

impl LogFile {
    /// Create a layer that log to a file.
    pub(crate) fn try_create_file_layer<S>(
        &self,
    ) -> Result<(impl tracing_subscriber::Layer<S>, WorkerGuard), EErrorLogFile>
    where
        S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    {
        #[cfg(feature = "chrono")]
        let prefix = format!(
            "{date}-{prefix}",
            date = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
            prefix = self.name
        );
        #[cfg(not(feature = "chrono"))]
        let prefix = self.name.clone();
        RollingBuilder::new()
            .max_log_files(self.max_files)
            .rotation(Into::<TracingRotation>::into(self.rotation))
            .filename_prefix(prefix)
            .filename_suffix("log")
            .build(&self.folder)
            .with_context(|_| RollingFileSnafu {
                path: self.folder.clone().join(&self.name),
            })
            .map(|rolling_appender| {
                NonBlockingBuilder::default()
                    .lossy(true)
                    .finish(rolling_appender)
            })
            .map(|(rolling_file, guard)| {
                (
                    fmt::layer()
                        .with_writer(rolling_file)
                        .with_ansi(false)
                        .with_filter(Into::<LevelFilter>::into(self.verbosity)),
                    guard,
                )
            })
            .inspect(|_| TranslateLogFile::info_setup_file(&self.folder))
    }

    // Defaults

    fn default_folder() -> PathBuf {
        dirs::state_dir().unwrap_or_else(|| "./logs".into())
    }

    const fn default_name() -> &'static str {
        "tracing"
    }

    const fn default_max_files() -> usize {
        7
    }

    const fn default_rotation() -> Rotation {
        Rotation::Never
    }

    const fn default_verbosity() -> Verbosity {
        Verbosity::Debug
    }
}

struct TranslateLogFile;
#[cfg_attr(test, mutants::skip)]
impl TranslateLogFile {
    fn info_setup_file(path: &Path) {
        tracing::info!(
            "Enabled file layer, logging at '{path}'",
            path = path.to_string_lossy()
        );
    }
}
