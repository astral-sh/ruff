use ruff_text_size::TextRange;

use super::PackageName;

/// A dependency's normalized distribution name and the range of its quoted requirement
/// in the file that declares it.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub struct DependencyDeclaration {
    name: PackageName,
    range: TextRange,
}

impl DependencyDeclaration {
    pub fn from_requirement(requirement: &str, range: TextRange) -> Option<Self> {
        Some(Self {
            name: PackageName::from_requirement(requirement)?,
            range,
        })
    }
}
