use std::borrow::Cow;

use itertools::Itertools;
use ruff_python_trivia::find_trailing_pragma_offset;
use rustc_hash::FxHashMap;

use super::AnnotatedImport;
use super::settings::Settings;
use super::types::{AliasData, ImportBlock, ImportFromData, TrailingComma};

fn push_inline_comment<'a>(comments: &mut Vec<Cow<'a, str>>, comment: Cow<'a, str>) {
    if find_trailing_pragma_offset(&comment).is_some() && comments.contains(&comment) {
        return;
    }
    comments.push(comment);
}

fn should_isolate_aliases(
    module: Option<&str>,
    names: &[super::AnnotatedAliasData<'_>],
    settings: &Settings,
) -> bool {
    settings.force_single_line
        && module.is_none_or(|module| !settings.single_line_exclusions.contains(module))
        && names.first().is_none_or(|alias| alias.name != "*")
}

pub(crate) fn normalize_imports<'a>(
    imports: Vec<AnnotatedImport<'a>>,
    settings: &Settings,
) -> ImportBlock<'a> {
    // Count how many non-isolated `from` statements contribute plain (or combined `as`)
    // aliases to each `ImportFromData` entry so we know when a single-line multi-alias
    // import like `from foo import a, b  # noqa: F401` will be merged with another statement.
    let mut merged_from_counts: FxHashMap<ImportFromData<'a>, usize> = FxHashMap::default();
    for import in &imports {
        if let AnnotatedImport::ImportFrom {
            module,
            names,
            level,
            is_lazy,
            ..
        } = import
            && !should_isolate_aliases(*module, names, settings)
            && names.iter().any(|alias| {
                alias.name != "*" && (alias.asname.is_none() || settings.combine_as_imports)
            })
        {
            *merged_from_counts
                .entry(ImportFromData {
                    module: *module,
                    level: *level,
                    is_lazy: *is_lazy,
                })
                .or_default() += 1;
        }
    }

    let mut block = ImportBlock::default();
    for (index, import) in imports.into_iter().enumerate() {
        match import {
            AnnotatedImport::Import {
                names,
                atop,
                inline,
            } => {
                // Associate the comments with the first alias (best effort).
                if let Some(name) = names.first() {
                    let comment_set = block
                        .import
                        .entry(AliasData {
                            name: name.name,
                            asname: name.asname,
                            is_lazy: name.is_lazy,
                        })
                        .or_default();
                    comment_set.first_index.get_or_insert(index);
                    for comment in atop {
                        comment_set.atop.push(comment.value);
                    }
                    for comment in inline {
                        comment_set.inline.push(comment.value);
                    }
                }

                // Create an entry for every alias.
                for name in &names {
                    block
                        .import
                        .entry(AliasData {
                            name: name.name,
                            asname: name.asname,
                            is_lazy: name.is_lazy,
                        })
                        .or_default()
                        .first_index
                        .get_or_insert(index);
                }
            }
            AnnotatedImport::ImportFrom {
                module,
                names,
                level,
                is_lazy,
                atop,
                inline,
                trailing,
                trailing_comma,
                single_line,
            } => {
                // Whether to track each member of the import as a separate entry.
                let isolate_aliases = should_isolate_aliases(module, &names, settings);
                let is_merged_single_line = !isolate_aliases
                    && single_line
                    && merged_from_counts
                        .get(&ImportFromData {
                            module,
                            level,
                            is_lazy,
                        })
                        .copied()
                        .unwrap_or(0)
                        > 1;

                // When a single-line multi-alias import is merged with another statement from
                // the same module (e.g. `from foo import a, b  # noqa: F401` and
                // `from foo import c`), move its trailing pragmas onto the aliases that came
                // from that line rather than duplicating them on the header or widening them to
                // unrelated aliases.
                let (alias_inline_pragmas, statement_inline): (Vec<_>, Vec<_>) =
                    if is_merged_single_line {
                        inline.into_iter().partition(|comment| {
                            find_trailing_pragma_offset(&comment.value).is_some()
                        })
                    } else {
                        (vec![], inline)
                    };

                // Insert comments on the statement itself.
                if isolate_aliases {
                    let mut first = true;
                    for alias in &names {
                        let import_from = block
                            .import_from_as
                            .entry((
                                ImportFromData {
                                    module,
                                    level,
                                    is_lazy,
                                },
                                AliasData {
                                    name: alias.name,
                                    asname: alias.asname,
                                    is_lazy: false,
                                },
                            ))
                            .or_default();
                        import_from.first_index.get_or_insert(index);

                        // Associate the comments above the import statement with the first alias
                        // (best effort).
                        if std::mem::take(&mut first) {
                            for comment in &atop {
                                import_from.comments.atop.push(comment.value.clone());
                            }
                        }

                        // Replicate the inline (and after) comments onto every member.
                        for comment in &statement_inline {
                            push_inline_comment(
                                &mut import_from.comments.inline,
                                comment.value.clone(),
                            );
                        }
                        for comment in &trailing {
                            import_from.comments.trailing.push(comment.value.clone());
                        }
                    }
                } else {
                    if let Some(alias) = names.first() {
                        let import_from = if alias.name == "*" {
                            block
                                .import_from_star
                                .entry(ImportFromData {
                                    module,
                                    level,
                                    is_lazy,
                                })
                                .or_default()
                        } else if alias.asname.is_none() || settings.combine_as_imports {
                            block
                                .import_from
                                .entry(ImportFromData {
                                    module,
                                    level,
                                    is_lazy,
                                })
                                .or_default()
                        } else {
                            block
                                .import_from_as
                                .entry((
                                    ImportFromData {
                                        module,
                                        level,
                                        is_lazy,
                                    },
                                    AliasData {
                                        name: alias.name,
                                        asname: alias.asname,
                                        is_lazy: false,
                                    },
                                ))
                                .or_default()
                        };
                        import_from.first_index.get_or_insert(index);

                        for comment in atop {
                            import_from.comments.atop.push(comment.value);
                        }
                        for comment in statement_inline {
                            push_inline_comment(&mut import_from.comments.inline, comment.value);
                        }
                        for comment in trailing {
                            import_from.comments.trailing.push(comment.value);
                        }
                    }
                }

                let propagate_trailing_comma =
                    !isolate_aliases && matches!(trailing_comma, TrailingComma::Present);
                // Whether the statement is split into one statement per aliased member, as in
                // `from a import (b, c as d,)`. The trailing comma belongs to the original
                // statement, so it shouldn't force split-out single statements onto multiple
                // lines, while two or more distinct non-aliased members keep it.
                let split_with_trailing_comma = propagate_trailing_comma
                    && !settings.combine_as_imports
                    && names.len() > 1
                    && names.iter().any(|alias| alias.asname.is_some());
                let keep_plain_trailing_comma = split_with_trailing_comma
                    && !names
                        .iter()
                        .filter(|alias| alias.asname.is_none() && alias.name != "*")
                        .map(|alias| alias.name)
                        .all_equal();

                // Create an entry for every alias (member) within the statement.
                for alias in names {
                    let import_from = if alias.name == "*" {
                        block
                            .import_from_star
                            .entry(ImportFromData {
                                module,
                                level,
                                is_lazy,
                            })
                            .or_default()
                    } else if !isolate_aliases
                        && (alias.asname.is_none() || settings.combine_as_imports)
                    {
                        block
                            .import_from
                            .entry(ImportFromData {
                                module,
                                level,
                                is_lazy,
                            })
                            .or_default()
                    } else {
                        block
                            .import_from_as
                            .entry((
                                ImportFromData {
                                    module,
                                    level,
                                    is_lazy,
                                },
                                AliasData {
                                    name: alias.name,
                                    asname: alias.asname,
                                    is_lazy: false,
                                },
                            ))
                            .or_default()
                    };
                    import_from.first_index.get_or_insert(index);

                    let comment_set = import_from
                        .aliases
                        .entry(AliasData {
                            name: alias.name,
                            asname: alias.asname,
                            is_lazy: false,
                        })
                        .or_default();

                    for comment in alias.atop {
                        comment_set.atop.push(comment.value);
                    }
                    for comment in alias.inline {
                        push_inline_comment(&mut comment_set.inline, comment.value);
                    }
                    for comment in &alias_inline_pragmas {
                        push_inline_comment(&mut comment_set.inline, comment.value.clone());
                    }
                    for comment in alias.trailing {
                        comment_set.trailing.push(comment.value);
                    }

                    // Propagate trailing commas.
                    let keep_trailing_comma = if split_with_trailing_comma {
                        keep_plain_trailing_comma && alias.asname.is_none()
                    } else {
                        propagate_trailing_comma
                    };
                    if keep_trailing_comma {
                        import_from.trailing_comma = TrailingComma::Present;
                    }
                }
            }
        }
    }
    block
}
