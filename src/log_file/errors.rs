use std::path::Path;

use snafu::{Backtrace, prelude::*};
use tracing_appender::rolling::InitError as RollingBuilderError;

use crate::errors::display_backtrace;

const ERROR: &str = "Log file error:";

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
#[non_exhaustive]
pub enum EErrorLogFile {
    /// Couldn't create a rolling file subscriber.
    ///
    /// Stores the path where the file should have been created.
    #[snafu(display(
        "
        {ERROR}
        Could not create rolling file at path '{path}'.
            Source: '{source}'
        {backtrace}
        ",
        path = path.to_string_lossy(),
        backtrace = display_backtrace(backtrace)
    ))]
    RollingFile {
        path: Box<Path>,
        source: RollingBuilderError,
        backtrace: Backtrace,
    },
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use core::mem;
    use std::{io, path::PathBuf};

    use super::*;
    use crate::testing::constants::STR_TEST;

    #[test]
    fn rolling_file() {
        struct Transmute {
            _context: &'static str,
            _source: io::Error,
        }
        // SAFETY:
        //
        // This isn't good but worst that can happen is UB for tests.
        // I don't really see another way to do it, because `RollingBuilderError`
        // has no public constructor, so there would be no way to tests our own error.
        let source: RollingBuilderError = unsafe {
            let transmute = Transmute {
                _context: STR_TEST,
                _source: io::Error::other(STR_TEST),
            };
            #[expect(
                clippy::transmute_undefined_repr,
                reason = "I'm aware, clippy, sadely I don't see another way"
            )]
            mem::transmute(transmute)
        };

        let actual = EErrorLogFile::RollingFile {
            path: PathBuf::from(STR_TEST).into_boxed_path(),
            source,
            backtrace: Backtrace::disabled(),
        };
        insta::assert_snapshot!(actual, @"
        Log file error:
        Could not create rolling file at path '0xDEADBEEF'.
            Source: '0xDEADBEEF: 0xDEADBEEF'
        Backtrace: Disabled (set RUST_BACKTRACE=1)
        ");
    }
}
