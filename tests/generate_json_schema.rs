use core::{error::Error, fmt};
use std::{fs::File, io::Write as _};

use ez_tracing::tracer::Tracer;
use miette::{Diagnostic, Severity};
use schemars::schema_for;

fn generate_json_schema() -> miette::Result<()> {
    let json_schema =
        serde_json::to_string_pretty(&schema_for!(Tracer)).map_err(|err| WrappedError {
            message: String::from("Couldn't transform JSON schema to JSON text"),
            cause: err,
        })?;

    let mut schema_file = File::create("./schema_ez_tracing.json").map_err(|err| WrappedError {
        message: String::from("Couldn't create JSON schema file."),
        cause: err,
    })?;

    write!(schema_file, "{json_schema}").map_err(|err| WrappedError {
        message: String::from("Couldn't write to JSON file."),
        cause: err,
    })?;

    Ok(())
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct WrappedError<T: Error> {
    message: String,
    cause: T,
}

impl<T: Error> fmt::Display for WrappedError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.message)?;
        write!(f, "{}", self.cause)
    }
}

impl<T: Error> Error for WrappedError<T> {
    fn cause(&self) -> Option<&dyn std::error::Error> {
        Some(&self.cause)
    }
}

impl<T: Error> Diagnostic for WrappedError<T> {
    fn severity(&self) -> Option<Severity> {
        Some(Severity::Error)
    }
}
