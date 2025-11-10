use opentelemetry_otlp::ExporterBuildError as ExporterError;
use snafu::{Backtrace, prelude::*};
use url::ParseError as UrlError;

use crate::errors::display_backtrace;

const ERROR: &str = "Telemetry error:";

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
#[non_exhaustive]
pub enum EErrorTelemetry {
    #[snafu(display(
        "
        {ERROR}
        Connecting to OTEL server:
            Source: '{source}'
        {backtrace}
        ",
        backtrace = display_backtrace(backtrace)
    ))]
    Exporter {
        source: ExporterError,
        backtrace: Backtrace,
    },
    /// The URL given to connect to the server is invalid.
    #[snafu(display(
        "
        {ERROR}
        Couldn't parse URL '{url}':
            '{source}'
        {backtrace}
        ",
        backtrace = display_backtrace(backtrace)
    ))]
    Url {
        url: String,
        source: UrlError,
        backtrace: Backtrace,
    },
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use url::ParseError;

    use super::*;
    use crate::testing::constants::STR_TEST;

    #[test]
    fn logger() {
        let actual = EErrorTelemetry::Exporter {
            source: ExporterError::InternalFailure(STR_TEST.to_owned()),
            backtrace: Backtrace::disabled(),
        };

        insta::assert_snapshot!(actual, @"
        Telemetry error:
        Connecting to OTEL server:
            Source: 'Reason: 0xDEADBEEF'
        Backtrace: Disabled (set RUST_BACKTRACE=1)
        ");
    }
    #[test]
    fn url() {
        let actual = EErrorTelemetry::Url {
            url: STR_TEST.to_owned(),
            source: ParseError::EmptyHost,
            backtrace: Backtrace::disabled(),
        };

        insta::assert_snapshot!(actual, @"
        Telemetry error:
        Couldn't parse URL '0xDEADBEEF':
            'empty host'
        Backtrace: Disabled (set RUST_BACKTRACE=1)
        ");
    }
}
