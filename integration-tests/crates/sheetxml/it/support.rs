//! Helpers shared by the model tests.

/// A line of `/proc/self/status`, in kibibytes.
pub fn status_kib(key: &str) -> u64 {
    diacraft_testkit_base::cost::status_kib(key).unwrap_or(0)
}
