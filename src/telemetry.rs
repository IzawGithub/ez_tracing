pub mod errors;

use core::time::Duration;
use std::collections::HashMap;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::{
    MetricExporter,
    Protocol,
    SpanExporter,
    WithExportConfig,
    WithHttpConfig,
};
use opentelemetry_sdk::{
    Resource,
    metrics::SdkMeterProvider,
    trace::{SdkTracer, SdkTracerProvider},
};
use tracing_opentelemetry::{MetricsLayer, OpenTelemetryLayer};
use tracing_subscriber::registry::LookupSpan;
use url::Url;

#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(feature = "bon", derive(bon::Builder))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Telemetry {
    /// Authentication to be used for the OpenTelemetry server.
    pub auth_header: Option<HashMap<String, String>>,
    /// Enable/disable the logger layer.
    #[cfg_attr(feature = "bon", builder(default = true))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<bool>"))]
    pub enable_logger: bool,
    /// Enable/disable the metric layer.
    #[cfg_attr(feature = "bon", builder(default = true))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<bool>"))]
    pub enable_metric: bool,
    /// Enable/disable the tracer layer.
    #[cfg_attr(feature = "bon", builder(default = true))]
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<bool>"))]
    pub enable_tracer: bool,
    /// URL of the OpenTelemetry server to connect to.
    #[cfg_attr(feature = "bon",
        builder(
            with = |url: &(impl AsRef<str> + ?Sized)| -> Result<_, EErrorTelemetry> {
                let url = url.as_ref();
                Url::parse(url).with_context(|_| UrlSnafu{ url })
            }
    ))]
    pub url_server: Url,
    /// Name of the service for Opentelemetry
    #[cfg_attr(feature = "bon", builder(into))]
    pub service_name: String,
}

impl Telemetry {
    // pub(crate) fn try_create_logger<S: tracing::Subscriber + for<'a>
    // LookupSpan<'a>>(     &self,
    // ) -> Result<Option<LoggerLayer<S, SdkLoggerProvider>>, ()> {
    //     self.enable_logger
    //         .then(|| {
    //             let builder_exporter = LogExporter::builder().with_http();

    //             self.config_endpoint(builder_exporter)
    //                 .build()
    //                 .map_err(|_| ()) // TODO
    //                 .map(|exporter| {
    //                     &SdkLoggerProvider::builder()
    //                         .with_batch_exporter(exporter)
    //                         .with_resource(self.create_resource())
    //                         .build()
    //                 })
    //                 .map(LoggerLayer::new)
    //         })
    //         .transpose()
    // }

    pub(crate) fn try_create_metrics<S: tracing::Subscriber + for<'a> LookupSpan<'a>>(
        &self,
    ) -> Result<Option<MetricsLayer<S, SdkMeterProvider>>, errors::TryCreateMetric> {
        self.enable_metric
            .then(|| {
                let builder_exporter = MetricExporter::builder().with_http();

                self.config_endpoint(builder_exporter)
                    .build()
                    .map_err(|err| errors::Exporter {
                        reason: err.to_string(),
                    })
                    .map_err(Into::<errors::TryCreateMetric>::into)
                    .map(|exporter| {
                        SdkMeterProvider::builder()
                            .with_periodic_exporter(exporter)
                            .with_resource(self.create_resource())
                            .build()
                    })
                    .map(MetricsLayer::new)
            })
            .transpose()
    }

    pub(crate) fn try_create_tracer<S: tracing::Subscriber + for<'a> LookupSpan<'a>>(
        &self,
    ) -> Result<Option<OpenTelemetryLayer<S, SdkTracer>>, errors::TryCreateTracer> {
        self.enable_tracer
            .then(|| {
                let builder_exporter = SpanExporter::builder().with_http();

                self.config_endpoint(builder_exporter)
                    .build()
                    .map_err(|err| errors::Exporter {
                        reason: err.to_string(),
                    }) // TODO
                    .map_err(Into::<errors::TryCreateTracer>::into)
                    .map(|exporter| {
                        SdkTracerProvider::builder()
                            .with_batch_exporter(exporter)
                            .with_resource(self.create_resource())
                            .build()
                            .tracer(self.service_name.clone())
                    })
                    .map(OpenTelemetryLayer::new)
            })
            .transpose()
    }

    fn config_endpoint<Exporter: WithExportConfig + WithHttpConfig>(
        &self,
        exporter: Exporter,
    ) -> Exporter {
        exporter
            .with_headers(self.auth_header.clone().unwrap_or_default())
            .with_endpoint(self.url_server.clone())
            .with_export_config(opentelemetry_otlp::ExportConfig {
                endpoint: Some(self.url_server.to_string()),
                timeout: Some(Duration::from_secs(5)),
                protocol: Protocol::HttpBinary,
            })
    }

    fn create_resource(&self) -> Resource {
        Resource::builder()
            .with_service_name(self.service_name.clone())
            .build()
    }
}
