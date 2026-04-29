use std::io::{Write as _, stderr, stdout};

#[cfg(feature = "log_file")]
use tracing_appender::non_blocking::WorkerGuard;

/// Guard for the tracer.
///
/// This should not be dropped.
/// Natural unwinding of this struct because of RAII will make sure to flush
/// traces to all required subscriber before exiting the program.
#[derive(Debug, Default)]
pub struct TracerGuard {
    #[cfg(feature = "log_file")]
    pub(super) file_guard: Option<WorkerGuard>,
}

impl Drop for TracerGuard {
    #[inline]
    fn drop(&mut self) {
        let _stdout = stdout().flush();
        let _stderr = stderr().flush();
    }
}
