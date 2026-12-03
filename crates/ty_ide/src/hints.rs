use ruff_db::QueryDb;
use ruff_db::files::File;
use ruff_db::source::source_text;
use ruff_python_ast::name::Name;
use ruff_text_size::TextRange;
use ty_python_semantic::Db as _;
use ty_python_semantic::types::ide_support::{
    UnreachableKind, unreachable_ranges, unused_bindings,
};

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Hint {
    pub range: TextRange,
    pub kind: HintKind,
}

impl Hint {
    pub fn message(&self) -> String {
        self.kind.message()
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum HintKind {
    UnusedBinding(Name),
    UnreachableCode(UnreachableKind),
}

impl HintKind {
    fn message(&self) -> String {
        match self {
            Self::UnusedBinding(name) => format!("`{name}` is unused"),
            Self::UnreachableCode(UnreachableKind::Unconditional) => {
                "Code is always unreachable".to_owned()
            }
            Self::UnreachableCode(UnreachableKind::CurrentAnalysis) => {
                "Code is unreachable\nThis may depend on your current environment and settings"
                    .to_owned()
            }
        }
    }
}

pub fn hints(db: &QueryDb, file: File) -> Vec<Hint> {
    if !ty_project::should_check_semantics(db, file) {
        return Vec::new();
    }

    let file = db.program_file(file);
    let unreachable = unreachable_ranges(db, file);

    let mut hints = unused_bindings(db, file)
        .iter()
        // Avoid a narrower unused-binding hint inside code that is already reported as unreachable.
        .filter(|binding| {
            unreachable.is_empty()
                || !unreachable
                    .iter()
                    .any(|range| range.range.contains_range(binding.range))
        })
        .map(|binding| Hint {
            range: binding.range,
            kind: HintKind::UnusedBinding(binding.name.clone()),
        })
        .collect::<Vec<_>>();

    let source = source_text(db, file.file(db));
    if let Some(notebook) = source.as_notebook() {
        // An LSP diagnostic belongs to one cell. Unreachable statements can be
        // merged across cells, so report each cell's actual contents separately.
        let offsets = notebook.cell_offsets();
        hints.reserve(unreachable.len());
        for unreachable in unreachable {
            let first_cell = offsets
                .partition_point(|offset| *offset <= unreachable.range.start())
                .saturating_sub(1);
            for cell in offsets
                .content_ranges()
                .skip(first_cell)
                .take_while(|cell| cell.start() < unreachable.range.end())
            {
                if let Some(range) = cell.intersect(unreachable.range)
                    && !range.is_empty()
                {
                    hints.push(Hint {
                        range,
                        kind: HintKind::UnreachableCode(unreachable.kind),
                    });
                }
            }
        }
    } else {
        hints.extend(unreachable.iter().map(|range| Hint {
            range: range.range,
            kind: HintKind::UnreachableCode(range.kind),
        }));
    }

    hints.sort_unstable_by(|left, right| {
        (left.range.start(), left.range.end(), &left.kind).cmp(&(
            right.range.start(),
            right.range.end(),
            &right.kind,
        ))
    });

    hints
}
