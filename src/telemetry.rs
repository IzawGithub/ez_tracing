pub mod auth;
pub mod errors;

use core::time::Duration;

use errors::ExporterSnafu;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{
    LogExporter,
    MetricExporter,
    Protocol,
    SpanExporter,
    WithExportConfig,
    WithHttpConfig,
};
use opentelemetry_sdk::{
    Resource,
    logs::SdkLoggerProvider,
    metrics::SdkMeterProvider,
    trace::{SdkTracer, SdkTracerProvider},
};
use opentelemetry_semantic_conventions::resource::SERVICE_NAME;
use snafu::prelude::*;
use tracing_opentelemetry::{MetricsLayer, OpenTelemetryLayer};
use tracing_subscriber::registry::LookupSpan;
use url::Url;

#[cfg(feature = "bon")]
use super::telemetry::errors::UrlSnafu;
use super::telemetry::{auth::TAuthHeader, errors::EErrorTelemetry};

#[derive(Debug, Clone)]
#[cfg_attr(feature = "bon", derive(bon::Builder))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Telemetry {
    /// Authentication to be used for the OpenTelemetry server.
    #[cfg_attr(feature = "json-schema", schemars(with = "Option<String>"))]
    pub auth_header: Option<Box<dyn TAuthHeader>>,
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

// Too annoying to test
#[cfg_attr(test, mutants::skip)]
impl PartialEq for Telemetry {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        // Ignore AuthHeader
        self.enable_logger == other.enable_logger
            && self.enable_metric == other.enable_metric
            && self.enable_tracer == other.enable_tracer
            && self.url_server == other.url_server
            && self.service_name == other.service_name
    }
}
impl Eq for Telemetry {}

impl Telemetry {
    pub(crate) fn try_create_logger<S: tracing::Subscriber + for<'a> LookupSpan<'a>>(
        &self,
    ) -> Result<Option<impl tracing_subscriber::Layer<S>>, EErrorTelemetry> {
        self.enable_logger
            .then(|| {
                let builder_exporter = LogExporter::builder().with_http();

                self.config_endpoint(builder_exporter)
                    .build()
                    .with_context(|_| ExporterSnafu)
                    .map(|exporter| {
                        OpenTelemetryTracingBridge::new(
                            &SdkLoggerProvider::builder()
                                .with_batch_exporter(exporter)
                                .with_resource(self.create_resource())
                                .build(),
                        )
                    })
            })
            .transpose()
    }

    pub(crate) fn try_create_metrics<S: tracing::Subscriber + for<'a> LookupSpan<'a>>(
        &self,
    ) -> Result<Option<MetricsLayer<S, SdkMeterProvider>>, EErrorTelemetry> {
        self.enable_metric
            .then(|| {
                let builder_exporter = MetricExporter::builder().with_http();

                self.config_endpoint(builder_exporter)
                    .build()
                    .with_context(|_| ExporterSnafu)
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
    ) -> Result<Option<OpenTelemetryLayer<S, SdkTracer>>, EErrorTelemetry> {
        self.enable_tracer
            .then(|| {
                let builder_exporter = SpanExporter::builder().with_http();

                self.config_endpoint(builder_exporter)
                    .build()
                    .with_context(|_| ExporterSnafu)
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
            .with_headers(
                self.auth_header
                    .as_ref()
                    .map(|auth_header| auth_header.header())
                    .unwrap_or_default(),
            )
            .with_endpoint(self.url_server.clone())
            .with_export_config(opentelemetry_otlp::ExportConfig {
                endpoint: Some(self.url_server.to_string()),
                timeout: Some(Duration::from_secs(5)),
                protocol: Protocol::HttpBinary,
            })
    }

    fn create_resource(&self) -> Resource {
        // TODO: Maybe not builder_empty?
        Resource::builder_empty()
            .with_attribute(opentelemetry::KeyValue::new(
                SERVICE_NAME,
                self.service_name.clone(),
            ))
            .build()
    }
}
