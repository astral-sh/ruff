//! An interface to selected declarations in an immutable, bundled stub.
//!
//! The packager records source identities using the real semantic index. Both the
//! full index and direct import lookup ask the same Salsa queries for these handles.
//! In particular, going to a definition after checking a call must give the same
//! definition (including parameter definitions) as checking the file first.

use ruff_python_ast::{HasNodeIndex, NodeKind, PythonVersion};
use ruff_text_size::{Ranged, TextRange};

use crate::ast_node_ref::AstNodeRef;
use crate::definition::{
    Definition, DefinitionKind, FunctionDefinitionKind, ParameterDefinitionNodeKind,
};
use crate::platform::PythonPlatform;
use crate::scope::ScopeId;
use crate::symbol::ScopedSymbolId;
use crate::{Db, FileScopeId, ProgramFile};

/// Entries are sorted by path, then by exported name. Missing entries require
/// the regular lookup, including when the name is absent from the file.
#[derive(Debug)]
pub struct ModuleInterface {
    pub path: &'static str,
    pub functions: &'static [InterfaceFunction],
    /// Only these identities need to be shared if a later request indexes the file.
    pub scopes: &'static [u32],
    pub nodes: &'static [u32],
}

impl ModuleInterface {
    pub fn function(&self, name: &str) -> Option<&'static InterfaceFunction> {
        self.functions
            .binary_search_by_key(&name, |f| f.name)
            .ok()
            .map(|index| &self.functions[index])
    }
}

#[derive(Debug)]
pub struct InterfaceFunction {
    pub name: &'static str,
    pub source: SourceDefinition,
    pub body: u32,
    pub parameters: &'static [InterfaceParameter],
    pub returns: &'static str,
}

#[derive(Debug)]
pub struct InterfaceParameter {
    pub name: &'static str,
    pub source: SourceDefinition,
    pub annotation: &'static str,
    pub kind: InterfaceParameterKind,
    pub has_default: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum InterfaceParameterKind {
    PositionalOnly,
    PositionalOrKeyword,
    KeywordOnly,
}

pub fn module_interface<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
) -> Option<&'static ModuleInterface> {
    let path = file.file(db).path(db).as_vendored_path()?.as_str();
    let interfaces = db.vendored_interfaces();
    let index = interfaces.binary_search_by_key(&path, |m| m.path).ok()?;
    // Scope and place numbering can depend on folded guards. The packager
    // currently emits just one environment, so never reuse its IDs elsewhere.
    if file.python_version(db) != PythonVersion::PY311
        || !matches!(file.program(db).python_platform(db), PythonPlatform::Identifier(p) if p == "linux")
        || file.program(db).custom_stdlib_search_path(db).is_some()
    {
        return None;
    }
    Some(&interfaces[index])
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, get_size2::GetSize)]
pub struct SourceDefinition {
    pub node: u32,
    pub start: u32,
    pub end: u32,
    pub symbol: u32,
    pub is_function: bool,
}

impl SourceDefinition {
    pub fn from_node(
        node: &(impl HasNodeIndex + Ranged),
        symbol: ScopedSymbolId,
        is_function: bool,
    ) -> Self {
        Self {
            node: node
                .node_index()
                .load()
                .as_u32()
                .expect("indexed source node"),
            start: node.start().into(),
            end: node.end().into(),
            symbol: symbol.as_u32(),
            is_function,
        }
    }

    pub fn definition<'db>(self, db: &'db dyn Db, scope: ScopeId<'db>) -> Definition<'db> {
        interface_definition(db, scope, self)
    }
}

#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
pub fn interface_scope<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    id: FileScopeId,
) -> ScopeId<'db> {
    ScopeId::new(db, file, id)
}

#[salsa::tracked(returns(copy), heap_size=ruff_memory_usage::heap_size)]
fn interface_definition<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    source: SourceDefinition,
) -> Definition<'db> {
    let file = scope.program_file(db);
    let range = TextRange::new(source.start.into(), source.end.into());
    let node = source.node.into();
    let kind = if source.is_function {
        DefinitionKind::Function(FunctionDefinitionKind::undecorated(
            AstNodeRef::from_interface(db, file, node, NodeKind::StmtFunctionDef, range),
        ))
    } else {
        DefinitionKind::Parameter(ParameterDefinitionNodeKind::Parameter(
            AstNodeRef::from_interface(db, file, node, NodeKind::ParameterWithDefault, range),
        ))
    };
    Definition::new(
        db,
        scope,
        ScopedSymbolId::from_u32(source.symbol).into(),
        kind,
        true,
    )
}
