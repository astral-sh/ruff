use crate::SystemTime;

/// A number representing the revision of a file.
///
/// Two revisions that don't compare equal signify that the file has been modified.
/// Revisions aren't guaranteed to be monotonically increasing or in any specific order.
///
/// Possible revisions are:
/// * The last modification time of the file.
/// * The hash of the file's content.
/// * The revision as it comes from an external system, for example the LSP.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Default, get_size2::GetSize)]
pub struct FileRevision(u128);

impl FileRevision {
    pub fn new(value: u128) -> Self {
        Self(value)
    }

    pub(crate) const fn zero() -> Self {
        Self(0)
    }

    #[must_use]
    pub(crate) fn as_u128(self) -> u128 {
        self.0
    }
}

impl From<u128> for FileRevision {
    fn from(value: u128) -> Self {
        FileRevision(value)
    }
}

impl From<u64> for FileRevision {
    fn from(value: u64) -> Self {
        FileRevision(u128::from(value))
    }
}

impl From<SystemTime> for FileRevision {
    fn from(time: SystemTime) -> Self {
        // Keep times on opposite sides of the Unix epoch distinct.
        match time.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(elapsed) => Self(elapsed.as_nanos()),
            Err(error) => Self(error.duration().as_nanos().wrapping_neg()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn revision_from_file_time() {
        let epoch = SystemTime::UNIX_EPOCH;
        let offset = Duration::from_micros(1);
        let after = FileRevision::from(epoch + offset);

        assert_ne!(after, FileRevision::from(epoch));
        if let Some(before) = epoch.checked_sub(offset) {
            assert_ne!(FileRevision::from(before), after);
            assert_ne!(FileRevision::from(before), FileRevision::from(epoch));
        }
    }
}
