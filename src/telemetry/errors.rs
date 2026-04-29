use core::{any::type_name, error::Error, fmt};

use miette::{Diagnostic, Severity};
use opentelemetry_otlp::ExporterBuildError as ExporterError;
use url::ParseError as UrlError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Exporter {
    pub reason: String,
}

impl Exporter {
    #[inline]
    #[must_use]
    pub fn new(reason: &ExporterError) -> Self {
        Self {
            reason: reason.to_string(),
        }
    }
}

impl Error for Exporter {}

impl fmt::Display for Exporter {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Coudln't connect to OTEL server.\n\tReason: `{reason}`",
            reason = self.reason
        )
    }
}

impl Diagnostic for Exporter {
    #[inline]
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(String::from(type_name::<Self>())))
    }

    #[inline]
    fn severity(&self) -> Option<Severity> {
        Some(Severity::Error)
    }
}

/// The URL given to connect to the server is invalid.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Url {
    pub potential_url: String,
    pub source: UrlError,
}

impl fmt::Display for Url {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Couldn't parse URL: `{}`", &self.potential_url)
    }
}

impl Error for Url {
    #[inline]
    fn cause(&self) -> Option<&dyn Error> {
        Some(&self.source)
    }
}

impl Diagnostic for Url {
    #[inline]
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(String::from(type_name::<Self>())))
    }

    #[inline]
    fn severity(&self) -> Option<Severity> {
        Some(Severity::Error)
    }
}

crate::error_enum! {
    pub TryCreateLogger: Exporter;
    pub TryCreateTracer: Exporter;
    pub TryCreateMetric: Exporter;
    pub Telemetry: TryCreateLogger, TryCreateTracer, TryCreateMetric;
}
