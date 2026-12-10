use ruff_text_size::TextRange;

use super::PackageName;

/// A PEP 723 requirement and the range of its quoted string in the Python source.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub struct ScriptDependency {
    name: PackageName,
    range: TextRange,
}

impl ScriptDependency {
    pub fn from_requirement(requirement: &str, range: TextRange) -> Option<Self> {
        Some(Self {
            name: PackageName::from_requirement(requirement)?,
            range,
        })
    }
}
