use ez_tracing::tracer::Tracer;

#[test]
fn default() {
    let tracer = Tracer {
        ..Default::default()
    };
    let actual = serde_json::to_value(&tracer).unwrap();

    insta::assert_json_snapshot!(
        actual,
        // Normalize output for feature flags
        {
            ".console.verbosity" => "Warn",
        },
        @r#"
    {
      "console": {
        "verbosity": "Warn"
      },
      "filters": []
    }
    "#
    );
}
