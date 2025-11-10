use std::{fs::File, io::Write as _};

use ez_tracing::tracer::Tracer;
use schemars::schema_for;
use snafu::{ResultExt as _, Whatever};

#[snafu::report]
fn generate_json_schema() -> Result<(), Whatever> {
    let json_schema = serde_json::to_string_pretty(&schema_for!(Tracer))
        .with_whatever_context(|_| "Couldn't transform JSON schema to JSON text.")?;

    let mut schema_file = File::create("./schema_ez_tracing.json")
        .with_whatever_context(|_| "Couldn't create JSON schema file.")?;

    write!(schema_file, "{json_schema}")
        .with_whatever_context(|_| "Couldn't write to JSON file.")?;

    Ok(())
}
