use ez_tracing::{
    console::{Console, Verbosity},
    errors::EErrorTracer,
    filter::Filter,
    tracer::Tracer,
    tracing,
};
use serde_json::json;

#[test]
#[snafu::report]
fn json_config() -> Result<(), EErrorTracer> {
    let config_json = json!({
        "$schema": "./schema_ez_tracing.json",
        "console": {
            "verbosity": "Debug"
        },
        "filters": [
            {
                "crate_name": "ez_tracing",
                "verbosity": "Off"
            }
        ]
    });
    let expected = Tracer {
        console: Console {
            verbosity: Verbosity::Debug,
        },
        filters: vec![Filter {
            crate_name: "ez_tracing".to_owned(),
            verbosity: Verbosity::Off,
        }],
        ..Default::default()
    };
    let actual = serde_json::from_value::<Tracer>(config_json).unwrap();

    let _guard = actual.try_setup_tracer()?;

    tracing::info!(
        "Serialization: '{}'",
        serde_json::to_string_pretty(&expected).unwrap()
    );

    // Tests, you don't need this

    assert_eq!(expected, actual);

    Ok(())
}
