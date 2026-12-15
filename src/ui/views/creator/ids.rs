//! Id generation for nodes added to the Visual Creator graph.

/// Returns a number derived from the current time, used to make new node ids unique.
///
/// Returns the low 32 bits of the nanoseconds since the Unix epoch, or 0 when the
/// system clock is set before the epoch.
pub(super) fn rand_id() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    nanos as u32
}
