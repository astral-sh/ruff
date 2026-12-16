use itertools::Itertools;

use super::AnnotatedImport;
use super::settings::Settings;
use super::types::{AliasData, ImportBlock, ImportFromData, TrailingComma};

pub(crate) fn normalize_imports<'a>(
    imports: Vec<AnnotatedImport<'a>>,
    settings: &Settings,
) -> ImportBlock<'a> {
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
            } => {
                // Whether to track each member of the import as a separate entry.
                let isolate_aliases = settings.force_single_line
                    && module
                        .is_none_or(|module| !settings.single_line_exclusions.contains(module))
                    && names.first().is_none_or(|alias| alias.name != "*");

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
                        for comment in &inline {
                            import_from.comments.inline.push(comment.value.clone());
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
                        for comment in inline {
                            import_from.comments.inline.push(comment.value);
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
                        comment_set.inline.push(comment.value);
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
