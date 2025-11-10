use snafu::{Backtrace, prelude::*};
use tracing_subscriber::util::TryInitError as InitSubscriberError;

use crate::log_file::errors::EErrorLogFile;
#[cfg(feature = "telemetry")]
use crate::telemetry::errors::EErrorTelemetry;

const ERROR: &str = "Tracer error:";

#[cfg_attr(not(debug_assertions), expect(unused_variables))]
/// Control how the backtrace is displayed in a error, depending on how the
/// crate was compiled.
pub(crate) fn display_backtrace(backtrace: &Backtrace) -> String {
    #[cfg(not(debug_assertions))]
    {
        "Backtrace: Disabled, built without debug info".to_owned()
    }
    #[cfg(debug_assertions)]
    {
        use std::env;
        if env::var("RUST_BACKTRACE").is_ok_and(|env_backtrace| env_backtrace != "0") {
            format!("Backtrace: '{backtrace}'")
        } else {
            "Backtrace: Disabled (set RUST_BACKTRACE=1)".to_owned()
        }
    }
}

/// Errors that can be returned by the [`Tracer`](crate::tracer::Tracer) struct.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum EErrorTracer {
    /// Couldn't initiate the subscriber.
    ///
    /// The most probable reason is because there is already a global subscriber
    /// that is setup.
    #[snafu(display(
        "
        {ERROR}
        Could not setup tracer subscriber.
            Source: '{source}'
        {backtrace}
        ",
        backtrace = display_backtrace(backtrace)
    ))]
    InitSubscriber {
        source: InitSubscriberError,
        backtrace: Backtrace,
    },
    /// Couldn't create the log file subscriber.
    ///
    /// The root cause is a [`io::Error`](`std::io::Error`).
    #[snafu(transparent)]
    LogFile {
        #[snafu(backtrace)]
        source: EErrorLogFile,
    },
    /// Couldn't create the telemetry subscriber.
    ///
    /// See the [`source`](EErrorTelemetry) for additional details.
    #[cfg(feature = "telemetry")]
    #[snafu(transparent)]
    Telemetry {
        #[snafu(backtrace)]
        source: EErrorTelemetry,
    },
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use core::{
        error::Error,
        fmt::{self, Display},
        mem,
    };

    use super::*;
    use crate::testing::constants::STR_TEST;

    #[test]
    fn init_subscriber() {
        #[derive(Debug)]
        struct TransmuteError;
        impl Display for TransmuteError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{STR_TEST}")
            }
        }
        impl Error for TransmuteError {}
        let error: Box<dyn Error + Send + Sync + 'static> = Box::new(TransmuteError);
        // SAFETY:
        //
        // This isn't good, but worst that can happen is UB for tests.
        // I don't really see another other way to do that, because
        // `RollingBuilderError` has no public constructor, so there would be no
        // way to tests our own error.
        let source: InitSubscriberError = unsafe { mem::transmute(error) };

        let actual = EErrorTracer::InitSubscriber {
            source,
            backtrace: Backtrace::disabled(),
        };

        insta::assert_snapshot!(actual, @"
        Tracer error:
        Could not setup tracer subscriber.
            Source: '0xDEADBEEF'
        Backtrace: Disabled (set RUST_BACKTRACE=1)
        ");
    }
}
