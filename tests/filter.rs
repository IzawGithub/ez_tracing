use ez_tracing::{
    console::{Console, Verbosity},
    errors::EErrorTracer,
    filter::Filter,
    testing::Testing,
    tracer::Tracer,
    tracing,
};

#[test]
#[snafu::report]
fn filter() -> Result<(), EErrorTracer> {
    let filters = vec![Filter {
        crate_name: "filter".to_owned(),
        verbosity: Verbosity::Off,
    }];
    let _guard = Tracer {
        console: Console {
            verbosity: Verbosity::Info,
        },
        // This will remove the internal trace from the `ez_tracing` crate
        filters: filters.clone(),
        ..Default::default()
    }
    .try_setup_tracer()?;

    let logs = || {
        tracing::info!("Shouldn't see this!");
        tracing::info!(target: "not_filtered", "Should see this!");
    };

    // Test, you don't need this

    let actual = Testing {
        filters,
        ..Default::default()
    }
    .trace_function(logs)
    .concat();

    insta::assert_snapshot!(actual, @"INFO not_filtered: Should see this!");

    Ok(())
}
