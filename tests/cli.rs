use clap::{
    Parser as _,
    builder::{
        Styles,
        styling::{AnsiColor, Effects, Style},
    },
};
use ez_tracing::{errors::EErrorTracer, testing::Testing, tracer::Tracer, tracing};

// Style taken from https://github.com/crate-ci/clap-cargo

const HEADER: Style = AnsiColor::Green.on_default().effects(Effects::BOLD);
const USAGE: Style = AnsiColor::Green.on_default().effects(Effects::BOLD);
const LITERAL: Style = AnsiColor::Cyan.on_default().effects(Effects::BOLD);
const PLACEHOLDER: Style = AnsiColor::Cyan.on_default();
const ERROR: Style = AnsiColor::Red.on_default().effects(Effects::BOLD);
const VALID: Style = AnsiColor::Cyan.on_default().effects(Effects::BOLD);
const INVALID: Style = AnsiColor::Yellow.on_default().effects(Effects::BOLD);

const STYLING: Styles = Styles::styled()
    .header(HEADER)
    .usage(USAGE)
    .literal(LITERAL)
    .placeholder(PLACEHOLDER)
    .error(ERROR)
    .valid(VALID)
    .invalid(INVALID);

/// Example CLI
#[derive(Debug, Clone, Default, clap::Parser)]
#[command(
    about,
    long_about = None,
    version,
    styles = STYLING,
)]
pub struct Args {
    #[command(flatten)]
    pub tracer: Tracer,
}

#[test]
#[snafu::report]
fn cli() -> Result<(), EErrorTracer> {
    let args = Args::try_parse().unwrap_or_default();
    let _guard = args.tracer.try_setup_tracer()?;

    let logs = || {
        println!(
            "Current verbosity: '{verbosity}'",
            verbosity = args.tracer.console.verbosity
        );
        tracing::error!("Error");
        tracing::warn!("Warn");
        tracing::info!("Info");
        tracing::debug!("Debug");
        tracing::trace!("Trace");
    };

    // Test, you don't need this

    let actual = Testing::default().trace_function(logs).concat();

    insta::assert_snapshot!(actual, @"
    ERROR cli: Error
    WARN cli: Warn
    INFO cli: Info
    DEBUG cli: Debug
    TRACE cli: Trace
    ");

    Ok(())
}
