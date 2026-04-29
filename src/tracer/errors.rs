use core::{any::type_name, error::Error, fmt};

use miette::{Diagnostic, Severity};

#[cfg(feature = "log_file")]
use crate::log_file::errors::LogFile;
#[cfg(feature = "telemetry")]
use crate::telemetry::errors::Telemetry;

/// Couldn't initiate the subscriber, because there is already a subscriber
/// that was initiated.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct InitSubscriber;

impl fmt::Display for InitSubscriber {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Could not setup subscriber, as it was already initiated")
    }
}

impl Error for InitSubscriber {}

impl Diagnostic for InitSubscriber {
    #[inline]
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(String::from(type_name::<Self>())))
    }

    #[inline]
    fn severity(&self) -> Option<Severity> {
        Some(Severity::Error)
    }
}

cfg_select! {
    all(feature = "telemetry", feature = "log_file") => crate::error_enum! { pub TrySetupTracer: InitSubscriber, LogFile, Telemetry; },
    feature = "log_file" => crate::error_enum! { pub TrySetupTracer: InitSubscriber, LogFile; },
    feature = "telemetry" => crate::error_enum! { pub TrySetupTracer: InitSubscriber, Telemetry; },
    _ => crate::error_enum! { pub TrySetupTracer: InitSubscriber; },
}
