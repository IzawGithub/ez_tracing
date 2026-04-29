//! This is an example of how to possibly handle and recover on a
//! [`EErrorTracer`].

use std::path::PathBuf;

use ez_tracing::{
    Verbosity,
    console::Console,
    log_file::LogFile,
    testing::Testing,
    tracer::{Tracer, errors::TrySetupTracer as ErrorTrySetupTracer},
    tracing,
};

#[test]
fn error_handling() -> miette::Result<()> {
    let mut tracer = Tracer {
        console: Console {
            verbosity: Verbosity::Info,
        },
        log_file: Some(LogFile {
            folder: PathBuf::from("\0./NotARealFolder"),
            name: "ez_tracing".to_owned(),
            verbosity: Verbosity::Info,
            ..Default::default()
        }),
        ..Default::default()
    };

    let _guard = loop {
        let result_tracer = tracer.try_setup_tracer();
        match result_tracer {
            Ok(guard) => break guard,
            Err(error_tracer) => handle_recoverable_error(&mut tracer, error_tracer)?,
        }
    };

    let logs = || tracing::info!("Succesfully recovered from error");

    // Test, you don't need this

    let actual = Testing::default().trace_function(logs).concat();

    insta::assert_snapshot!(actual, @"INFO error_handling: Succesfully recovered from error");

    Ok(())
}

fn handle_recoverable_error(
    tracer: &mut Tracer,
    error_tracer: ErrorTrySetupTracer,
) -> Result<(), ErrorTrySetupTracer> {
    match error_tracer {
        ErrorTrySetupTracer::InitSubscriber { .. } => Err(error_tracer),
        // So because we can't create the LogFile, we can simply skip it
        ErrorTrySetupTracer::LogFile { .. } => {
            tracer.log_file = None;
            Ok(())
        }
        _ => unreachable!(),
    }
}
