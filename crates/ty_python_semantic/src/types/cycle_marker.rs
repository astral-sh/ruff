use super::Type;

/// Tracks whether normalization consulted the current cycle head.
pub(super) struct CycleMarker<'db> {
    value: Type<'db>,
    was_read: bool,
}

impl<'db> CycleMarker<'db> {
    pub(super) fn new(value: Type<'db>) -> Self {
        Self {
            value,
            was_read: false,
        }
    }

    pub(super) fn read(&mut self) -> Type<'db> {
        self.was_read = true;
        self.value
    }

    pub(super) fn was_read(&self) -> bool {
        self.was_read
    }
}
