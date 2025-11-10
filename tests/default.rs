use ez_tracing::{log_file::LogFile, tracer::Tracer};

#[test]
fn default() {
    let tracer = Tracer {
        log_file: Some(LogFile::default()),
        ..Default::default()
    };
    let mut actual = serde_json::to_value(&tracer).unwrap();
    actual
        .as_object_mut()
        .map(|object| {
            object.insert("telemetry".into(), "None".into());
            object.insert("tokio".into(), "None".into());
        })
        .unwrap();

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
      "filters": [],
      "log_file": {
        "folder": "/home/izaw/.local/state",
        "max_files": 7,
        "name": "tracing",
        "rotation": "Never",
        "verbosity": "Debug"
      },
      "telemetry": "None",
      "tokio": "None"
    }
    "#
    );
}
