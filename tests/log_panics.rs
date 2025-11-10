use std::panic;

use ez_tracing::{
    console::{Console, Verbosity},
    testing::Testing,
    tracer::Tracer,
    tracing,
};

#[test]
fn log_panics() {
    let tracer = Tracer {
        console: Console {
            verbosity: Verbosity::Info,
        },
        ..Default::default()
    };
    let _guard = tracer.try_setup_tracer().unwrap();

    let logs = || {
        // As long as the binary isn't compiled with panic="abort", this will log the
        // panic message and continue unwinding.
        let _panic = panic::catch_unwind(|| {
            panic!("Logged the panic");
        })
        .inspect_err(|panic| {
            tracing::error!("Panic message: '{}'", panic.downcast_ref::<&str>().unwrap());
        });
    };

    // Test, you don't need this

    let actual = Testing::default().trace_function(logs).concat();

    insta::assert_snapshot!(actual, @"ERROR log_panics: Panic message: 'Logged the panic'");
}
