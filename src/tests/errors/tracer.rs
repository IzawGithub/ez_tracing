#[cfg(feature = "log_file")]
use std::path::PathBuf;

use miette::GraphicalReportHandler;

#[cfg(feature = "log_file")]
use crate::log_file::errors as LogFileErrors;
#[cfg(feature = "telemetry")]
use crate::telemetry::errors as TelemetryErrors;
use crate::{testing::constants::STR_TEST, tracer::errors};

#[cfg(feature = "log_file")]
fn log_file() -> LogFileErrors::LogFile {
    LogFileErrors::LogFile::TryCreateFileLayer(LogFileErrors::TryCreateFileLayer::Rolling(
        LogFileErrors::Rolling {
            path: PathBuf::from(STR_TEST).into_boxed_path(),
            reason: STR_TEST.to_owned(),
        },
    ))
}
#[cfg(feature = "telemetry")]
fn telemetry() -> TelemetryErrors::Telemetry {
    TelemetryErrors::Telemetry::TryCreateMetric(TelemetryErrors::TryCreateMetric::Exporter(
        TelemetryErrors::Exporter {
            reason: STR_TEST.to_owned(),
        },
    ))
}

cfg_select! {
    all(feature = "log_file", feature = "telemetry") => {
        #[expect(clippy::shadow_unrelated, reason = "Tests")]
        #[test]
        fn try_setup_tracer_log_file_and_telemetry() {
            let actual = {
                let error = errors::TrySetupTracer::InitSubscriber(errors::InitSubscriber);
                let mut result = String::new();
                let handler = GraphicalReportHandler::default().with_show_related_as_nested(true);
                let _ignore = handler.render_report(&mut result, &error);
                result = format!("{result}\n");

                let error = errors::TrySetupTracer::LogFile(log_file());
                let _ignore = handler.render_report(&mut result, &error);
                result = format!("{result}\n");

                let error = errors::TrySetupTracer::Telemetry(telemetry());
                let _ignore = handler.render_report(&mut result, &error);
                result
            };

            insta::assert_snapshot!(actual);
        }
    }
    feature = "log_file" => {
        #[expect(clippy::shadow_unrelated, reason = "Tests")]
        #[test]
        fn try_setup_tracer_log_file() {
            let actual = {
                let error = errors::TrySetupTracer::InitSubscriber(errors::InitSubscriber);
                let mut result = String::new();
                let handler = GraphicalReportHandler::default().with_show_related_as_nested(true);
                let _ignore = handler.render_report(&mut result, &error);
                result = format!("{result}\n");

                let error = errors::TrySetupTracer::LogFile(log_file());
                let _ignore = handler.render_report(&mut result, &error);
                result
            };

            insta::assert_snapshot!(actual);
        }
    }
    feature = "telemetry" => {
        #[expect(clippy::shadow_unrelated, reason = "Tests")]
        #[test]
        fn try_setup_tracer_telemetry() {
            let actual = {
                let error = errors::TrySetupTracer::InitSubscriber(errors::InitSubscriber);
                let mut result = String::new();
                let handler = GraphicalReportHandler::default().with_show_related_as_nested(true);
                let _ignore = handler.render_report(&mut result, &error);
                result = format!("{result}\n");

                let error = errors::TrySetupTracer::Telemetry(telemetry());
                let _ignore = handler.render_report(&mut result, &error);
                result
            };

            insta::assert_snapshot!(actual);
        }
    }
    _ => {
        #[test]
        fn try_setup_tracer() {
            let actual = {
                let error = errors::TrySetupTracer::InitSubscriber(errors::InitSubscriber);
                let mut result = String::new();
                let _ignore = GraphicalReportHandler::default()
                    .with_show_related_as_nested(true)
                    .render_report(&mut result, &error);
                result
            };

            insta::assert_snapshot!(actual);
        }
    }
}

#[test]
fn init_subscriber() {
    let actual = {
        let error = errors::InitSubscriber;
        let mut result = String::new();
        let _ignore = GraphicalReportHandler::default()
            .with_show_related_as_nested(true)
            .render_report(&mut result, &error);
        result
    };

    insta::assert_snapshot!(actual);
}
