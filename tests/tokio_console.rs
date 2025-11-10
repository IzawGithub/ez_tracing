// Compile this tests and your binaries with:
// RUSTFLAGS="--cfg tokio_unstable"

use ez_tracing::{tokio::Tokio, tracer::Tracer};
use snafu::{Whatever, prelude::*};
use tokio::{io::AsyncReadExt as _, net::TcpStream};

#[cfg(feature = "tokio")]
#[tokio::test]
#[snafu::report]
async fn tokio_console() -> Result<(), Whatever> {
    let _guard = Tracer {
        tokio: Some(Tokio),
        ..Default::default()
    }
    .try_setup_tracer()
    .with_whatever_context(|error| format!("{error}"))?;

    let mut stream = TcpStream::connect("localhost:6669")
        .await
        .with_whatever_context(|_| "Could not listen on Tokio console port")?;

    let mut buffer = vec![];
    stream
        .read_buf(&mut buffer)
        .await
        .with_whatever_context(|_| "Could not read from TCP stream")?;

    assert!(!buffer.is_empty());

    Ok(())
}
