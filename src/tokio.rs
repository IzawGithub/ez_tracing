use tracing_subscriber::registry::LookupSpan;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
#[cfg_attr(feature = "clap", derive(clap::Args))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Tokio;

impl Tokio {
    pub(crate) fn create_console_layer<S>(&self) -> impl tracing_subscriber::Layer<S>
    where
        S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    {
        console_subscriber::ConsoleLayer::builder().spawn()
    }
}
