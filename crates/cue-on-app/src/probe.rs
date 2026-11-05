//! Port: which DJ apps are running (ADR-0012). Adapters name the processes; tests inject a fixed list.

pub trait RunningAppProbe {
    /// Apps (named as sinks name them) with at least one running process.
    fn running(&self) -> Result<Vec<String>, String>;
}

/// A fixed answer, for tests and for `CUE_ON_TEST_RUNNING_APPS` in the CLI.
pub struct FixedProbe(pub Vec<String>);

impl RunningAppProbe for FixedProbe {
    fn running(&self) -> Result<Vec<String>, String> {
        Ok(self.0.clone())
    }
}
