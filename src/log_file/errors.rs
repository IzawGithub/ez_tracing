use core::{any::type_name, error::Error, fmt};
use std::path::Path;

use miette::{Diagnostic, Severity};
use tracing_appender::rolling::InitError;

/// Couldn't create a rolling file subscriber.
///
/// Stores the path where the file should have been created.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Rolling {
    pub path: Box<Path>,
    pub reason: String,
}

impl Rolling {
    #[inline]
    #[must_use]
    pub fn new<IntoPath: Into<Box<Path>>>(path: IntoPath, reason: &InitError) -> Self {
        Self {
            path: path.into(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for Rolling {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Could not create rolling file at path `{path}`.\n\t Reason: `{reason}`",
            path = self.path.to_string_lossy(),
            reason = self.reason
        )
    }
}

impl Error for Rolling {}

impl Diagnostic for Rolling {
    #[inline]
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(String::from(type_name::<Self>())))
    }

    #[inline]
    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new("Check permission?"))
    }

    #[inline]
    fn severity(&self) -> Option<miette::Severity> {
        Some(Severity::Warning)
    }
}

crate::error_enum! {
    pub TryCreateFileLayer: Rolling;
    pub LogFile: TryCreateFileLayer;
}
