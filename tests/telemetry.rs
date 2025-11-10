use ez_tracing::{
    telemetry::{
        Telemetry,
        auth::{TAuthHeader, basic_auth::BasicAuth},
    },
    tracer::Tracer,
    tracing,
};
use secrecy::SecretString;
use snafu::{Whatever, prelude::*};
use tokio::{io::AsyncReadExt as _, net::TcpListener};
use url::Url;

const URL: &str = "localhost:4317";

#[tokio::test]
#[snafu::report]
async fn telemetry() -> Result<(), Whatever> {
    let server = TcpListener::bind(URL)
        .await
        .with_whatever_context(|_| "Couldn't create the telemetry server")?;

    let telemetry = Telemetry {
        // You can connect to a server than need authentication, by using one of
        // the struct in [`common::auth`], or by creating your own, by implementing
        // [`common::auth::TAuthHeader`].
        // This is an example of how to connect to a server using basicauth.
        auth_header: Some(Box::new(BasicAuth {
            login: "login".to_owned(),
            password: SecretString::new("password".into()),
        }) as Box<dyn TAuthHeader>),
        enable_logger: true,
        enable_metric: true,
        enable_tracer: true,
        url_server: Url::parse(&format!("http://{URL}"))
            .with_whatever_context(|error| format!("{error}"))?,
        service_name: "MyCoolService".to_owned(),
    };

    let _guard = Tracer {
        telemetry: Some(telemetry),
        ..Default::default()
    }
    .try_setup_tracer()
    .with_whatever_context(|error| format!("{error}"))?;

    tracing::info!("Telemetry setup");

    // Test, you don't need this

    let (mut stream, _socket) = server
        .accept()
        .await
        .with_whatever_context(|_| "Couldn't accept the telemetry connection")?;

    let mut buffer = vec![];
    stream
        .read_buf(&mut buffer)
        .await
        .with_whatever_context(|_| "Could not read from TCP stream")?;

    assert!(!buffer.is_empty());

    Ok(())
}
