#[cfg(feature = "clap")]
#[test]
fn clap() {
    use clap::CommandFactory as _;

    use crate::tracer::Tracer;

    #[derive(clap::Parser)]
    struct Command {
        #[command(flatten)]
        pub tracer: Tracer,
    }

    Command::command().debug_assert();
}
