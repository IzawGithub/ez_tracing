use ez_tracing::{
    console::{Console, Verbosity},
    errors::EErrorTracer,
    testing::Testing,
    tracer::Tracer,
};

#[test]
#[snafu::report]
fn basic() -> Result<(), EErrorTracer> {
    let _guard = Tracer {
        console: Console {
            verbosity: Verbosity::Info,
        },
        ..Default::default()
    }
    .try_setup_tracer()?;

    // Test, you don't need this

    let actual = Testing::default().trace_function(logs).concat();

    insta::assert_snapshot!(actual, @"
    INFO logs: basic: Tracing message
    INFO logs: basic: Log message
    ");

    Ok(())
}

#[tracing::instrument]
fn logs() {
    tracing::info!("Tracing message");
    log::info!("Log message");
}
