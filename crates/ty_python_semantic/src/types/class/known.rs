use crate::{
    Db, Program, ProgramEnvironment,
    place::{DefinedPlace, Definedness, Place, known_module_symbol},
    types::{
        Binding, ClassLiteral, ClassType, GenericContext, KnownInstanceType, StaticClassLiteral,
        SubclassOfType, Type, binding_type,
        bound_super::{BoundSuperError, BoundSuperType},
        class::CodeGeneratorKind,
        constraints::{ConstraintSet, ConstraintSetBuilder},
        context::InferContext,
        diagnostic::SUPER_CALL_IN_NAMED_TUPLE_METHOD,
        infer::nearest_enclosing_class,
        known_instance::DeprecatedInstance,
    },
};
use ruff_python_ast as ast;
use ruff_python_ast::PythonVersion;
use rustc_hash::FxHashSet;
use std::{
    borrow::Cow,
    sync::{LazyLock, Mutex},
};
use ty_module_resolver::{ImportingFile, KnownModule, file_to_module};
use ty_python_core::{SemanticIndex, Truthiness, scope::NodeWithScopeKind};

/// Classes that ty recognizes by name, such as `builtins.int` or `typing.Iterable`.
///
/// Each variant documents the class's fully qualified name. The classes are
/// grouped by module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, get_size2::GetSize)]
#[cfg_attr(test, derive(strum_macros::EnumIter))]
pub enum KnownClass {
    /// `abc.ABCMeta`
    ABCMeta,

    /// `annotated_doc.main.Doc`
    AnnotatedDoc,

    /// `builtins.BaseException`
    BaseException,
    /// `builtins.BaseExceptionGroup`
    BaseExceptionGroup,
    /// `builtins.bool`
    Bool,
    /// `builtins.bytearray`
    Bytearray,
    /// `builtins.bytes`
    Bytes,
    /// `builtins.classmethod`
    Classmethod,
    /// `builtins.complex`
    Complex,
    /// `builtins.dict`
    Dict,
    /// `builtins.Exception`
    Exception,
    /// `builtins.ExceptionGroup`
    ExceptionGroup,
    /// `builtins.float`
    Float,
    /// `builtins.frozenset`
    FrozenSet,
    /// `builtins.int`
    Int,
    /// `builtins.list`
    List,
    /// `builtins.memoryview`
    Memoryview,
    /// `builtins.NotImplementedError`
    NotImplementedError,
    /// `builtins.object`
    Object,
    /// `builtins.property`
    Property,
    /// `builtins.range`
    Range,
    /// `builtins.sentinel` on Python 3.15+, otherwise `typing_extensions.sentinel`.
    Sentinel,
    /// `builtins.set`
    Set,
    /// `builtins.slice`
    Slice,
    /// `builtins.staticmethod`
    Staticmethod,
    /// `builtins.str`
    Str,
    /// `builtins.super`
    Super,
    /// `builtins.tuple`
    Tuple,
    /// `builtins.type`
    Type,
    /// `builtins.Warning`
    Warning,

    /// `collections.ChainMap`
    ChainMap,
    /// `collections.Counter`
    Counter,
    /// `collections.defaultdict`
    DefaultDict,
    /// `collections.deque`
    Deque,
    /// `collections.OrderedDict`
    OrderedDict,

    /// `dataclasses.Field`
    Field,
    /// `dataclasses.KW_ONLY`
    KwOnly,

    /// `django.db.models.base.Model`
    DjangoModel,

    /// `django.db.models.fields.DateField`
    DjangoDateField,
    /// `django.db.models.fields.Field`
    DjangoField,

    /// `django.db.models.fields.related.ForeignKey`
    DjangoForeignKey,

    /// `django.forms.models.ModelForm`
    DjangoModelForm,

    /// `rest_framework.serializers.ModelSerializer`
    DjangoModelSerializer,

    /// `enum.auto`
    Auto,
    /// `enum.Enum`
    Enum,
    /// `enum.EnumType` on Python 3.11+, otherwise `enum.EnumMeta`.
    EnumType,
    /// `enum.Flag`
    Flag,
    /// `enum.IntEnum`
    IntEnum,
    /// `enum.IntFlag`
    IntFlag,
    /// `enum.member`
    Member,
    /// `enum.nonmember`
    Nonmember,
    /// `enum.property`
    EnumProperty,
    /// `enum.StrEnum`
    StrEnum,

    /// `factory.base.FactoryMetaClass`
    FactoryMetaClass,

    /// `functools.partial`
    FunctoolsPartial,

    /// `pathlib.Path`
    Path,

    /// `pydantic.config.ConfigDict`
    PydanticConfigDict,

    /// `pydantic.main.BaseModel`
    PydanticBaseModel,

    /// `pydantic.root_model.RootModel`
    PydanticRootModel,

    /// `pydantic.types.Strict`
    PydanticStrict,

    /// `pydantic_settings.main.BaseSettings`
    PydanticBaseSettings,
    /// `pydantic_settings.main.SettingsConfigDict`
    PydanticSettingsConfigDict,

    /// `_pytest._py.path.LocalPath`
    PytestLocalPath,

    /// `_pytest.mark.structures._ParametrizeMarkDecorator`
    PytestParametrizeMarkDecorator,

    /// `sqlmodel.main.SQLModel`
    SqlModelSqlModel,

    /// `string.templatelib.Template`
    Template,

    /// `sys._version_info`
    VersionInfo,

    /// `ty_extensions._internal.AsyncIterable`
    TyExtensionsAsyncIterable,
    /// `ty_extensions._internal.AsyncIterator`
    TyExtensionsAsyncIterator,
    /// `ty_extensions._internal.ConstraintSet`
    ConstraintSet,
    /// `ty_extensions._internal.ConstraintSetSolution`
    ConstraintSetSolution,
    /// `ty_extensions._internal.GenericContext`
    GenericContext,
    /// `ty_extensions._internal.Iterable`
    TyExtensionsIterable,
    /// `ty_extensions._internal.Iterator`
    TyExtensionsIterator,
    /// `ty_extensions._internal.NamedTupleLike`
    NamedTupleLike,
    /// `ty_extensions._internal.Specialization`
    Specialization,

    /// `types.AsyncGeneratorType`
    AsyncGeneratorType,
    /// `types.BuiltinFunctionType`
    BuiltinFunctionType,
    /// `types.CoroutineType`
    CoroutineType,
    /// `types.EllipsisType`, available at runtime since Python 3.10.
    /// Typeshed also defines the alias `builtins.ellipsis`.
    EllipsisType,
    /// `types.FunctionType`
    FunctionType,
    /// `types.GeneratorType`
    GeneratorType,
    /// `types.GenericAlias`
    GenericAlias,
    /// `types.GetSetDescriptorType`
    GetSetDescriptorType,
    /// `types.MemberDescriptorType`
    MemberDescriptorType,
    /// `types.MethodType`
    MethodType,
    /// `types.MethodWrapperType`
    MethodWrapperType,
    /// `types.ModuleType`
    ModuleType,
    /// `types.NotImplementedType`
    NotImplementedType,
    /// `types.UnionType`
    UnionType,
    /// `types.WrapperDescriptorType`
    WrapperDescriptorType,

    /// `_typeshed.NoneType`, a re-export of `types.NoneType` (available since Python 3.10).
    NoneType,
    /// `_typeshed.SupportsKeysAndGetItem`
    SupportsKeysAndGetItem,

    /// `_typeshed._type_checker_internals.NamedTupleFallback`
    NamedTupleFallback,
    /// `_typeshed._type_checker_internals.TypedDictFallback`
    TypedDictFallback,

    /// `typing._Alias`
    StdlibAlias,
    /// `typing.AsyncGenerator`
    AsyncGenerator,
    /// `typing.AsyncIterator`
    AsyncIterator,
    /// `typing.Awaitable`
    Awaitable,
    /// `typing.Coroutine`
    Coroutine,
    /// `typing.Generator`
    Generator,
    /// `typing.Hashable`
    Hashable,
    /// `typing.Iterable`
    Iterable,
    /// `typing.Iterator`
    Iterator,
    /// `typing.Mapping`
    Mapping,
    /// `typing.MutableMapping`
    MutableMapping,
    /// `typing._NoDefaultType` on Python 3.13+, otherwise `typing_extensions._NoDefaultType`.
    NoDefaultType,
    /// `typing.ParamSpec`
    ParamSpec,
    /// `typing._ProtocolMeta`
    ProtocolMeta,
    /// `typing.AbstractSet`
    AbstractSet,
    /// `typing.MutableSet`
    MutableSet,
    /// `typing.Sequence`
    Sequence,
    /// `typing.MutableSequence`
    MutableSequence,
    /// `typing._SpecialForm`
    SpecialForm,
    /// `typing.SupportsIndex`
    SupportsIndex,
    /// `typing.TypeAliasType` on Python 3.12+, otherwise `typing_extensions.TypeAliasType`.
    TypeAliasType,
    /// `typing.TypeVar`
    TypeVar,
    /// `typing.TypeVarTuple` on Python 3.11+, otherwise `typing_extensions.TypeVarTuple`.
    TypeVarTuple,

    /// `typing_extensions.deprecated`
    Deprecated,
    /// `typing_extensions.NewType`
    NewType,
    /// `typing_extensions.ParamSpec`, which backports newer `typing.ParamSpec` features.
    ExtensionsParamSpec,
    /// `typing_extensions.ParamSpecArgs`
    ParamSpecArgs,
    /// `typing_extensions.ParamSpecKwargs`
    ParamSpecKwargs,
    /// `typing_extensions.Doc`
    ExtensionsDoc,
    /// `typing_extensions.TypeAliasType`, which can be distinct from `typing.TypeAliasType`.
    ExtensionsTypeAliasType,
    /// `typing_extensions._TypedDict`
    ExtensionTypedDictFallback,
    /// `typing_extensions.TypeVar`, which backports newer `typing.TypeVar` features.
    ExtensionsTypeVar,
    /// `typing_extensions.TypeVarTuple`, which backports newer `typing.TypeVarTuple` features.
    ExtensionsTypeVarTuple,

    /// `unittest.case.TestCase`
    UnittestTestCase,
}

bitflags::bitflags! {
    /// For the precise meaning of each property, see the corresponding `is_*` method on [`KnownClass`].
    ///
    /// When adding a property, review every class in [`KnownClass::properties`] and set
    /// the corresponding flag for each class it applies to.
    struct Properties: u8 {
        const ENUM_SUBCLASS_WITH_MEMBERS = 1 << 0;
        const TYPED_DICT_SUBCLASS = 1 << 1;
        const TUPLE_SUBCLASS = 1 << 2;
        const PROTOCOL = 1 << 3;
        const FALLBACK_CLASS = 1 << 4;
        const SINGLETON = 1 << 5;
    }
}

impl KnownClass {
    /// Return whether this class is known to have `type` as its runtime metaclass.
    ///
    /// Built-in and extension types can inherit from collection ABCs only in their stubs. Those
    /// bases must not give the runtime class an inferred protocol metaclass.
    pub(super) fn has_known_type_metaclass(self, python_version: PythonVersion) -> bool {
        match self {
            Self::Bool
            | Self::Object
            | Self::Bytes
            | Self::Bytearray
            | Self::Memoryview
            | Self::Type
            | Self::Int
            | Self::Float
            | Self::Complex
            | Self::Str
            | Self::List
            | Self::Tuple
            | Self::Range
            | Self::Set
            | Self::FrozenSet
            | Self::Dict
            | Self::Slice
            | Self::Property
            | Self::BaseException
            | Self::Exception
            | Self::Warning
            | Self::BaseExceptionGroup
            | Self::ExceptionGroup
            | Self::Staticmethod
            | Self::Classmethod
            | Self::Super
            | Self::NotImplementedError
            | Self::GenericAlias
            | Self::ModuleType
            | Self::FunctionType
            | Self::MethodType
            | Self::MethodWrapperType
            | Self::WrapperDescriptorType
            | Self::MemberDescriptorType
            | Self::GetSetDescriptorType
            | Self::UnionType
            | Self::GeneratorType
            | Self::AsyncGeneratorType
            | Self::CoroutineType
            | Self::NotImplementedType
            | Self::BuiltinFunctionType
            | Self::EllipsisType
            | Self::Deque => true,

            Self::Sentinel => python_version >= PythonVersion::PY315,

            Self::Enum
            | Self::EnumProperty
            | Self::EnumType
            | Self::Auto
            | Self::Member
            | Self::Nonmember
            | Self::StrEnum
            | Self::IntEnum
            | Self::Flag
            | Self::IntFlag
            | Self::ABCMeta
            | Self::NoneType
            | Self::SupportsKeysAndGetItem
            | Self::Awaitable
            | Self::Coroutine
            | Self::Generator
            | Self::AsyncGenerator
            | Self::Deprecated
            | Self::StdlibAlias
            | Self::SpecialForm
            | Self::TypeVar
            | Self::ParamSpec
            | Self::ExtensionsParamSpec
            | Self::ParamSpecArgs
            | Self::ParamSpecKwargs
            | Self::ProtocolMeta
            | Self::TypeVarTuple
            | Self::ExtensionsTypeVarTuple
            | Self::TypeAliasType
            | Self::ExtensionsTypeAliasType
            | Self::NoDefaultType
            | Self::NewType
            | Self::Hashable
            | Self::SupportsIndex
            | Self::Iterable
            | Self::Iterator
            | Self::AsyncIterator
            | Self::AbstractSet
            | Self::MutableSet
            | Self::Sequence
            | Self::MutableSequence
            | Self::Mapping
            | Self::MutableMapping
            | Self::ExtensionsTypeVar
            | Self::ExtensionTypedDictFallback
            | Self::ChainMap
            | Self::Counter
            | Self::DefaultDict
            | Self::OrderedDict
            | Self::VersionInfo
            | Self::Field
            | Self::KwOnly
            | Self::NamedTupleFallback
            | Self::NamedTupleLike
            | Self::TypedDictFallback
            | Self::Template
            | Self::Path
            | Self::FunctoolsPartial
            | Self::ConstraintSet
            | Self::ConstraintSetSolution
            | Self::GenericContext
            | Self::Specialization
            | Self::TyExtensionsAsyncIterable
            | Self::TyExtensionsAsyncIterator
            | Self::TyExtensionsIterable
            | Self::TyExtensionsIterator
            | Self::UnittestTestCase
            | Self::AnnotatedDoc
            | Self::ExtensionsDoc
            | Self::DjangoModel
            | Self::DjangoField
            | Self::DjangoDateField
            | Self::DjangoForeignKey
            | Self::DjangoModelForm
            | Self::DjangoModelSerializer
            | Self::FactoryMetaClass
            | Self::PydanticBaseModel
            | Self::PydanticBaseSettings
            | Self::PydanticConfigDict
            | Self::PydanticSettingsConfigDict
            | Self::PydanticRootModel
            | Self::PydanticStrict
            | Self::PytestLocalPath
            | Self::PytestParametrizeMarkDecorator
            | Self::SqlModelSqlModel => false,
        }
    }

    pub(crate) const fn is_bool(self) -> bool {
        matches!(self, Self::Bool)
    }

    pub(crate) const fn is_special_form(self) -> bool {
        matches!(self, Self::SpecialForm)
    }

    /// Determine whether instances of this class are always truthy, always falsy,
    /// or have an ambiguous truthiness.
    ///
    /// Returns `None` for `KnownClass::Tuple`, since the truthiness of a tuple
    /// depends on its spec.
    pub(crate) const fn bool(self) -> Option<Truthiness> {
        match self {
            // N.B. It's only generally safe to infer `Truthiness::AlwaysTrue` for a `KnownClass`
            // variant if the class's `__bool__` method always returns the same thing *and* the
            // class is `@final`.
            //
            // E.g. `ModuleType.__bool__` always returns `True`, but `ModuleType` is not `@final`.
            // Equally, `range` is `@final`, but its `__bool__` method can return `False`.
            Self::EllipsisType
            | Self::NoDefaultType
            | Self::MethodType
            | Self::Slice
            | Self::FunctionType
            | Self::VersionInfo
            | Self::TypeAliasType
            | Self::ExtensionsTypeAliasType
            | Self::TypeVar
            | Self::ExtensionsTypeVar
            | Self::ParamSpec
            | Self::ExtensionsParamSpec
            | Self::ParamSpecArgs
            | Self::ParamSpecKwargs
            | Self::TypeVarTuple
            | Self::ExtensionsTypeVarTuple
            | Self::Sentinel
            | Self::WrapperDescriptorType
            | Self::MemberDescriptorType
            | Self::GetSetDescriptorType
            | Self::UnionType
            | Self::GeneratorType
            | Self::AsyncGeneratorType
            | Self::MethodWrapperType
            | Self::CoroutineType
            | Self::BuiltinFunctionType
            | Self::Template => Some(Truthiness::AlwaysTrue),

            Self::NoneType => Some(Truthiness::AlwaysFalse),

            Self::BaseException
            | Self::Exception
            | Self::Warning
            | Self::NotImplementedError
            | Self::ExceptionGroup
            | Self::Object
            | Self::OrderedDict
            | Self::BaseExceptionGroup
            | Self::Bool
            | Self::Str
            | Self::List
            | Self::GenericAlias
            | Self::NewType
            | Self::StdlibAlias
            | Self::Hashable
            | Self::SupportsIndex
            | Self::Set
            | Self::Int
            | Self::Type
            | Self::Bytes
            | Self::Bytearray
            | Self::Memoryview
            | Self::Range
            | Self::FrozenSet
            | Self::Property
            | Self::SpecialForm
            | Self::Dict
            | Self::ModuleType
            | Self::ChainMap
            | Self::Complex
            | Self::Counter
            | Self::DefaultDict
            | Self::Deque
            | Self::Float
            | Self::Enum
            | Self::EnumProperty
            | Self::EnumType
            | Self::Auto
            | Self::Member
            | Self::Nonmember
            | Self::StrEnum
            | Self::IntEnum
            | Self::Flag
            | Self::IntFlag
            | Self::ABCMeta
            | Self::Iterable
            | Self::TyExtensionsAsyncIterable
            | Self::TyExtensionsAsyncIterator
            | Self::TyExtensionsIterable
            | Self::Iterator
            | Self::TyExtensionsIterator
            | Self::AsyncIterator
            | Self::AbstractSet
            | Self::MutableSet
            | Self::Sequence
            | Self::MutableSequence
            | Self::Mapping
            | Self::MutableMapping
            | Self::SupportsKeysAndGetItem
            | Self::Staticmethod
            | Self::Classmethod
            | Self::Super
            | Self::Awaitable
            | Self::Coroutine
            | Self::Generator
            | Self::AsyncGenerator
            | Self::Deprecated
            | Self::Field
            | Self::KwOnly
            | Self::NamedTupleFallback
            | Self::NamedTupleLike
            | Self::ConstraintSet
            | Self::ConstraintSetSolution
            | Self::GenericContext
            | Self::Specialization
            | Self::ProtocolMeta
            | Self::FunctoolsPartial
            | Self::Path
            | Self::ExtensionTypedDictFallback
            | Self::TypedDictFallback
            | Self::UnittestTestCase
            | Self::AnnotatedDoc
            | Self::ExtensionsDoc
            | Self::DjangoModel
            | Self::DjangoField
            | Self::DjangoDateField
            | Self::DjangoForeignKey
            | Self::DjangoModelForm
            | Self::DjangoModelSerializer
            | Self::FactoryMetaClass
            | Self::PydanticBaseModel
            | Self::PydanticBaseSettings
            | Self::PydanticConfigDict
            | Self::PydanticSettingsConfigDict
            | Self::PydanticRootModel
            | Self::PydanticStrict
            | Self::PytestLocalPath
            | Self::PytestParametrizeMarkDecorator
            | Self::SqlModelSqlModel => Some(Truthiness::Ambiguous),

            // Evaluating `NotImplementedType` in a boolean context was deprecated in Python 3.9
            // and raises a `TypeError` in Python >=3.14
            // (see https://docs.python.org/3/library/constants.html#NotImplemented)
            Self::NotImplementedType => Some(Truthiness::Ambiguous),

            Self::Tuple => None,
        }
    }

    pub(in crate::types) const fn is_builtin_enum_base(self) -> bool {
        matches!(
            self,
            Self::Enum | Self::IntEnum | Self::StrEnum | Self::Flag | Self::IntFlag
        )
    }

    // Inline this large match so the compiler can optimize each predicate for the one flag it tests.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn properties(self) -> Properties {
        // Keep this match exhaustive so that new known classes need to be categorized.
        // Do not merge match arms so that diffs are easy to review.
        match self {
            Self::PydanticConfigDict => Properties::TYPED_DICT_SUBCLASS,
            Self::PydanticSettingsConfigDict => Properties::TYPED_DICT_SUBCLASS,

            Self::Tuple => Properties::TUPLE_SUBCLASS,
            Self::VersionInfo => Properties::TUPLE_SUBCLASS,

            Self::NamedTupleFallback => Properties::FALLBACK_CLASS | Properties::TUPLE_SUBCLASS,

            Self::ExtensionTypedDictFallback => Properties::FALLBACK_CLASS,
            Self::TypedDictFallback => Properties::FALLBACK_CLASS,

            Self::AsyncGenerator => Properties::PROTOCOL,
            Self::AsyncIterator => Properties::PROTOCOL,
            Self::Awaitable => Properties::PROTOCOL,
            Self::Coroutine => Properties::PROTOCOL,
            Self::Generator => Properties::PROTOCOL,
            Self::Hashable => Properties::PROTOCOL,
            Self::Iterable => Properties::PROTOCOL,
            Self::Iterator => Properties::PROTOCOL,
            Self::NamedTupleLike => Properties::PROTOCOL,
            Self::SupportsIndex => Properties::PROTOCOL,
            Self::SupportsKeysAndGetItem => Properties::PROTOCOL,
            Self::TyExtensionsAsyncIterable => Properties::PROTOCOL,
            Self::TyExtensionsAsyncIterator => Properties::PROTOCOL,
            Self::TyExtensionsIterable => Properties::PROTOCOL,
            Self::TyExtensionsIterator => Properties::PROTOCOL,

            Self::EllipsisType => Properties::SINGLETON,
            Self::NoDefaultType => Properties::SINGLETON,
            Self::NoneType => Properties::SINGLETON,
            Self::NotImplementedType => Properties::SINGLETON,

            Self::ABCMeta => Properties::empty(),
            Self::AbstractSet => Properties::empty(),
            Self::AnnotatedDoc => Properties::empty(),
            Self::AsyncGeneratorType => Properties::empty(),
            Self::Auto => Properties::empty(),
            Self::BaseException => Properties::empty(),
            Self::BaseExceptionGroup => Properties::empty(),
            Self::Bool => Properties::empty(),
            Self::BuiltinFunctionType => Properties::empty(),
            Self::Bytearray => Properties::empty(),
            Self::Bytes => Properties::empty(),
            Self::ChainMap => Properties::empty(),
            Self::Classmethod => Properties::empty(),
            Self::Complex => Properties::empty(),
            Self::ConstraintSet => Properties::empty(),
            Self::ConstraintSetSolution => Properties::empty(),
            Self::CoroutineType => Properties::empty(),
            Self::Counter => Properties::empty(),
            Self::DefaultDict => Properties::empty(),
            Self::Deprecated => Properties::empty(),
            Self::Deque => Properties::empty(),
            Self::Dict => Properties::empty(),
            Self::DjangoDateField => Properties::empty(),
            Self::DjangoField => Properties::empty(),
            Self::DjangoForeignKey => Properties::empty(),
            Self::DjangoModel => Properties::empty(),
            Self::DjangoModelForm => Properties::empty(),
            Self::DjangoModelSerializer => Properties::empty(),
            Self::Enum => Properties::empty(),
            Self::EnumProperty => Properties::empty(),
            Self::EnumType => Properties::empty(),
            Self::Exception => Properties::empty(),
            Self::ExceptionGroup => Properties::empty(),
            Self::ExtensionsDoc => Properties::empty(),
            Self::ExtensionsParamSpec => Properties::empty(),
            Self::ExtensionsTypeAliasType => Properties::empty(),
            Self::ExtensionsTypeVar => Properties::empty(),
            Self::ExtensionsTypeVarTuple => Properties::empty(),
            Self::FactoryMetaClass => Properties::empty(),
            Self::Field => Properties::empty(),
            Self::Flag => Properties::empty(),
            Self::Float => Properties::empty(),
            Self::FrozenSet => Properties::empty(),
            Self::FunctionType => Properties::empty(),
            Self::FunctoolsPartial => Properties::empty(),
            Self::GeneratorType => Properties::empty(),
            Self::GenericAlias => Properties::empty(),
            Self::GenericContext => Properties::empty(),
            Self::GetSetDescriptorType => Properties::empty(),
            Self::Int => Properties::empty(),
            Self::IntEnum => Properties::empty(),
            Self::IntFlag => Properties::empty(),
            Self::KwOnly => Properties::empty(),
            Self::List => Properties::empty(),
            Self::Mapping => Properties::empty(),
            Self::Member => Properties::empty(),
            Self::MemberDescriptorType => Properties::empty(),
            Self::Memoryview => Properties::empty(),
            Self::MethodType => Properties::empty(),
            Self::MethodWrapperType => Properties::empty(),
            Self::ModuleType => Properties::empty(),
            Self::MutableMapping => Properties::empty(),
            Self::MutableSequence => Properties::empty(),
            Self::MutableSet => Properties::empty(),
            Self::NewType => Properties::empty(),
            Self::Nonmember => Properties::empty(),
            Self::NotImplementedError => Properties::empty(),
            Self::Object => Properties::empty(),
            Self::OrderedDict => Properties::empty(),
            Self::ParamSpec => Properties::empty(),
            Self::ParamSpecArgs => Properties::empty(),
            Self::ParamSpecKwargs => Properties::empty(),
            Self::Path => Properties::empty(),
            Self::Property => Properties::empty(),
            Self::ProtocolMeta => Properties::empty(),
            Self::PydanticBaseModel => Properties::empty(),
            Self::PydanticBaseSettings => Properties::empty(),
            Self::PydanticRootModel => Properties::empty(),
            Self::PydanticStrict => Properties::empty(),
            Self::PytestLocalPath => Properties::empty(),
            Self::PytestParametrizeMarkDecorator => Properties::empty(),
            Self::Range => Properties::empty(),
            Self::Sentinel => Properties::empty(),
            Self::Sequence => Properties::empty(),
            Self::Set => Properties::empty(),
            Self::Slice => Properties::empty(),
            Self::SpecialForm => Properties::empty(),
            Self::Specialization => Properties::empty(),
            Self::SqlModelSqlModel => Properties::empty(),
            Self::Staticmethod => Properties::empty(),
            Self::StdlibAlias => Properties::empty(),
            Self::Str => Properties::empty(),
            Self::StrEnum => Properties::empty(),
            Self::Super => Properties::empty(),
            Self::Template => Properties::empty(),
            Self::Type => Properties::empty(),
            Self::TypeAliasType => Properties::empty(),
            Self::TypeVar => Properties::empty(),
            Self::TypeVarTuple => Properties::empty(),
            Self::UnionType => Properties::empty(),
            Self::UnittestTestCase => Properties::empty(),
            Self::Warning => Properties::empty(),
            Self::WrapperDescriptorType => Properties::empty(),
        }
    }

    /// Return `true` if this class is a subclass of `enum.Enum` *and* has enum members, i.e.
    /// if it is an "actual" enum, not `enum.Enum` itself or a similar custom enum class.
    pub(crate) fn is_enum_subclass_with_members(self) -> bool {
        self.properties()
            .contains(Properties::ENUM_SUBCLASS_WITH_MEMBERS)
    }

    /// Return `true` if this class is a (true) subclass of `typing.TypedDict`.
    pub(crate) fn is_typed_dict_subclass(self) -> bool {
        self.properties().contains(Properties::TYPED_DICT_SUBCLASS)
    }

    /// Return `true` if this class is `tuple` itself or a subclass of `tuple`.
    pub(crate) fn is_tuple_subclass(self) -> bool {
        self.properties().contains(Properties::TUPLE_SUBCLASS)
    }

    /// Return `true` if this class is a protocol class.
    ///
    /// In an ideal world, perhaps we wouldn't hardcode this knowledge here;
    /// instead, we'd just look at the bases for these classes, as we do for
    /// all other classes. However, the special casing here helps us out in
    /// two important ways:
    ///
    /// 1. It helps us avoid Salsa cycles when creating types such as "instance of `str`"
    ///    and "instance of `sys._version_info`". These types are constructed very early
    ///    on, but it causes problems if we attempt to infer the types of their bases
    ///    too soon.
    /// 2. It's probably more performant.
    pub(crate) fn is_protocol(self) -> bool {
        self.properties().contains(Properties::PROTOCOL)
    }

    /// Return `true` if this class is a typeshed fallback class which is used to provide attributes and
    /// methods for another type (e.g. `NamedTupleFallback` for actual `NamedTuple`s). These fallback
    /// classes need special treatment in some places. For example, implicit usages of `Self` should not
    /// be eagerly replaced with the fallback class itself. Instead, `Self` should eventually be treated
    /// as referring to the destination type (e.g. the actual `NamedTuple`).
    pub(crate) fn is_fallback_class(self) -> bool {
        self.properties().contains(Properties::FALLBACK_CLASS)
    }

    pub(crate) fn name(self, python_version: PythonVersion) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Object => "object",
            Self::Bytes => "bytes",
            Self::Bytearray => "bytearray",
            Self::Memoryview => "memoryview",
            Self::Tuple => "tuple",
            Self::Range => "range",
            Self::Int => "int",
            Self::Float => "float",
            Self::Complex => "complex",
            Self::FrozenSet => "frozenset",
            Self::Str => "str",
            Self::Set => "set",
            Self::Dict => "dict",
            Self::List => "list",
            Self::Type => "type",
            Self::Slice => "slice",
            Self::Property => "property",
            Self::BaseException => "BaseException",
            Self::BaseExceptionGroup => "BaseExceptionGroup",
            Self::Exception => "Exception",
            Self::Warning => "Warning",
            Self::NotImplementedError => "NotImplementedError",
            Self::ExceptionGroup => "ExceptionGroup",
            Self::Staticmethod => "staticmethod",
            Self::Classmethod => "classmethod",
            Self::Awaitable => "Awaitable",
            Self::Coroutine => "Coroutine",
            Self::Generator => "Generator",
            Self::AsyncGenerator => "AsyncGenerator",
            Self::Deprecated => "deprecated",
            Self::GenericAlias => "GenericAlias",
            Self::ModuleType => "ModuleType",
            Self::FunctionType => "FunctionType",
            Self::MethodType => "MethodType",
            Self::UnionType => "UnionType",
            Self::MethodWrapperType => "MethodWrapperType",
            Self::WrapperDescriptorType => "WrapperDescriptorType",
            Self::MemberDescriptorType => "MemberDescriptorType",
            Self::GetSetDescriptorType => "GetSetDescriptorType",
            Self::BuiltinFunctionType => "BuiltinFunctionType",
            Self::GeneratorType => "GeneratorType",
            Self::AsyncGeneratorType => "AsyncGeneratorType",
            Self::CoroutineType => "CoroutineType",
            Self::NoneType => "NoneType",
            Self::SupportsKeysAndGetItem => "SupportsKeysAndGetItem",
            Self::SpecialForm => "_SpecialForm",
            Self::TypeVar => "TypeVar",
            Self::ExtensionsTypeVar => "TypeVar",
            Self::ParamSpec => "ParamSpec",
            Self::ExtensionsParamSpec => "ParamSpec",
            Self::ParamSpecArgs => "ParamSpecArgs",
            Self::ParamSpecKwargs => "ParamSpecKwargs",
            Self::TypeVarTuple => "TypeVarTuple",
            Self::ExtensionsTypeVarTuple => "TypeVarTuple",
            Self::Sentinel => "sentinel",
            Self::TypeAliasType | Self::ExtensionsTypeAliasType => "TypeAliasType",
            Self::NoDefaultType => "_NoDefaultType",
            Self::NewType => "NewType",
            Self::Hashable => "Hashable",
            Self::SupportsIndex => "SupportsIndex",
            Self::ChainMap => "ChainMap",
            Self::Counter => "Counter",
            Self::DefaultDict => "defaultdict",
            Self::Deque => "deque",
            Self::OrderedDict => "OrderedDict",
            Self::Enum => "Enum",
            Self::EnumProperty => "property",
            Self::EnumType => {
                if python_version >= PythonVersion::PY311 {
                    "EnumType"
                } else {
                    "EnumMeta"
                }
            }
            Self::Auto => "auto",
            Self::Member => "member",
            Self::Nonmember => "nonmember",
            Self::StrEnum => "StrEnum",
            Self::IntEnum => "IntEnum",
            Self::Flag => "Flag",
            Self::IntFlag => "IntFlag",
            Self::ABCMeta => "ABCMeta",
            Self::Super => "super",
            Self::Iterable => "Iterable",
            Self::TyExtensionsAsyncIterable => "AsyncIterable",
            Self::TyExtensionsAsyncIterator => "AsyncIterator",
            Self::TyExtensionsIterable => "Iterable",
            Self::Iterator => "Iterator",
            Self::TyExtensionsIterator => "Iterator",
            Self::AsyncIterator => "AsyncIterator",
            Self::AbstractSet => "AbstractSet",
            Self::MutableSet => "MutableSet",
            Self::Sequence => "Sequence",
            Self::MutableSequence => "MutableSequence",
            Self::Mapping => "Mapping",
            Self::MutableMapping => "MutableMapping",
            // For example, `typing.List` is defined as `List = _Alias()` in typeshed
            Self::StdlibAlias => "_Alias",
            // This is the name the type of `sys.version_info` has in typeshed,
            // which is different to what `type(sys.version_info).__name__` is at runtime.
            // (At runtime, `type(sys.version_info).__name__ == "version_info"`,
            // which is impossible to replicate in the stubs since the sole instance of the class
            // also has that name in the `sys` module.)
            Self::VersionInfo => "_version_info",
            Self::EllipsisType => "EllipsisType",
            Self::NotImplementedType => "NotImplementedType",
            Self::Field => "Field",
            Self::KwOnly => "KW_ONLY",
            Self::NamedTupleFallback => "NamedTupleFallback",
            Self::NamedTupleLike => "NamedTupleLike",
            Self::ConstraintSet => "ConstraintSet",
            Self::ConstraintSetSolution => "ConstraintSetSolution",
            Self::GenericContext => "GenericContext",
            Self::Specialization => "Specialization",
            Self::TypedDictFallback => "TypedDictFallback",
            Self::ExtensionTypedDictFallback => "_TypedDict",
            Self::Template => "Template",
            Self::Path => "Path",
            Self::FunctoolsPartial => "partial",
            Self::ProtocolMeta => "_ProtocolMeta",
            Self::UnittestTestCase => "TestCase",
            Self::AnnotatedDoc | Self::ExtensionsDoc => "Doc",
            Self::DjangoModel => "Model",
            Self::DjangoField => "Field",
            Self::DjangoDateField => "DateField",
            Self::DjangoForeignKey => "ForeignKey",
            Self::DjangoModelForm => "ModelForm",
            Self::DjangoModelSerializer => "ModelSerializer",
            Self::FactoryMetaClass => "FactoryMetaClass",
            Self::PydanticBaseModel => "BaseModel",
            Self::PydanticBaseSettings => "BaseSettings",
            Self::PydanticConfigDict => "ConfigDict",
            Self::PydanticSettingsConfigDict => "SettingsConfigDict",
            Self::PydanticRootModel => "RootModel",
            Self::PydanticStrict => "Strict",
            Self::PytestLocalPath => "LocalPath",
            Self::PytestParametrizeMarkDecorator => "_ParametrizeMarkDecorator",
            Self::SqlModelSqlModel => "SQLModel",
        }
    }

    pub(crate) fn display(self, python_version: PythonVersion) -> impl std::fmt::Display {
        std::fmt::from_fn(move |f| {
            write!(
                f,
                "{module}.{class}",
                module = self.canonical_module(python_version),
                class = self.name(python_version)
            )
        })
    }

    /// Look up a [`KnownClass`] in its canonical module and return a [`Type`] representing all
    /// possible instances of the class. If this class is generic, this will use the default
    /// specialization.
    ///
    /// If the class cannot be found, a debug-level log message will be emitted stating this.
    #[track_caller]
    pub fn to_instance<'db>(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        debug_assert_ne!(
            self,
            KnownClass::Tuple,
            "Use `Type::heterogeneous_tuple` or `Type::homogeneous_tuple` to create `tuple` instances"
        );

        #[salsa::tracked(
            returns(copy),
            cycle_initial=|_, id, _, _| Type::divergent(id),
            cycle_fn=|db, cycle, previous: &Type<'db>, result: Type<'db>, argument: KnownClassArgument<'db>| {
                let env = ProgramEnvironment::from_program(argument.program(db));
                result.cycle_normalized(db, &env, *previous, cycle)
            },
            heap_size=ruff_memory_usage::heap_size,
        )]
        fn known_class_to_instance<'db>(
            db: &'db dyn Db,
            argument: KnownClassArgument<'db>,
        ) -> Type<'db> {
            let env = &ProgramEnvironment::from_program(argument.program(db));
            argument
                .class(db)
                .to_class_literal(db, env)
                .to_class_type(db)
                .map(|class| Type::instance(db, env, class))
                .unwrap_or_else(Type::unknown)
        }

        known_class_to_instance(db, KnownClassArgument::new(db, self, env.program(db)))
    }

    /// Similar to [`KnownClass::to_instance`], but returns the Unknown-specialization where each type
    /// parameter is specialized to `Unknown`.
    #[track_caller]
    pub(crate) fn to_instance_unknown<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        debug_assert_ne!(
            self,
            KnownClass::Tuple,
            "Use `Type::heterogeneous_tuple` or `Type::homogeneous_tuple` to create `tuple` instances"
        );
        self.try_to_class_literal(db, env)
            .map(|literal| Type::instance(db, env, literal.unknown_specialization(db)))
            .unwrap_or_else(Type::unknown)
    }

    /// Look up a generic [`KnownClass`] in its canonical module and return a [`Type`] representing a
    /// specialization of that class.
    ///
    /// If the class cannot be found, or if you provide a specialization with the wrong number of
    /// types, a debug-level log message will be emitted stating this.
    pub(crate) fn to_specialized_class_type<'t, 'db, T>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        specialization: T,
    ) -> Option<ClassType<'db>>
    where
        T: Into<Cow<'t, [Type<'db>]>>,
        'db: 't,
    {
        fn to_specialized_class_type_impl<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            class: KnownClass,
            class_literal: StaticClassLiteral<'db>,
            specialization: Cow<[Type<'db>]>,
            generic_context: GenericContext<'db>,
        ) -> ClassType<'db> {
            if specialization.len() != generic_context.len(db) {
                // a cache of the `KnownClass`es that we have already seen mismatched-arity
                // specializations for (and therefore that we've already logged a warning for)
                static MESSAGES: LazyLock<Mutex<FxHashSet<KnownClass>>> =
                    LazyLock::new(Mutex::default);
                if MESSAGES.lock().unwrap().insert(class) {
                    tracing::info!(
                        "Wrong number of types when specializing {}. \
                 Falling back to default specialization for the symbol instead.",
                        class.display(env.python_version(db))
                    );
                }
                return class_literal.default_specialization(db);
            }

            class_literal
                .apply_specialization(db, |_| generic_context.specialize(db, specialization))
        }

        let class_literal = self
            .to_class_literal(db, env)
            .as_class_literal()?
            .as_static()?;
        let generic_context = class_literal.generic_context(db)?;
        let specialization = specialization.into();

        Some(to_specialized_class_type_impl(
            db,
            env,
            self,
            class_literal,
            specialization,
            generic_context,
        ))
    }

    /// Look up a [`KnownClass`] in its canonical module and return a [`Type`] representing all
    /// possible instances of the generic class with a specialization.
    ///
    /// If the class cannot be found, or if you provide a specialization with the wrong number of
    /// types, a debug-level log message will be emitted stating this.
    #[track_caller]
    pub(crate) fn to_specialized_instance<'t, 'db, T>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        specialization: T,
    ) -> Type<'db>
    where
        T: Into<Cow<'t, [Type<'db>]>>,
        'db: 't,
    {
        debug_assert_ne!(
            self,
            KnownClass::Tuple,
            "Use `Type::heterogeneous_tuple` or `Type::homogeneous_tuple` to create `tuple` instances"
        );
        self.to_specialized_class_type(db, env, specialization)
            .and_then(|class_type| Type::from(class_type).to_instance_approximation(db, env))
            .unwrap_or_else(Type::unknown)
    }

    /// Look up a [`KnownClass`] in its canonical module.
    ///
    /// Lookup errors are logged when the cached query executes.
    fn lookup_class_literal<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Result<Option<StaticClassLiteral<'db>>, KnownClassLookupError<'db>> {
        #[salsa::tracked(returns(copy), cycle_initial=|_, _, _, _| Ok(None), heap_size=ruff_memory_usage::heap_size)]
        fn known_class_to_class_literal<'db>(
            db: &'db dyn Db,
            argument: KnownClassArgument<'db>,
        ) -> Result<Option<StaticClassLiteral<'db>>, KnownClassLookupError<'db>> {
            let program = argument.program(db);
            let env = &ProgramEnvironment::from_program(program);
            let python_version = env.python_version(db);
            let class = argument.class(db);
            let module = class.canonical_module(python_version);
            let third_party = module.is_third_party();
            let symbol = known_module_symbol(db, env, module, class.name(python_version)).place;
            let result = match symbol {
                Place::Defined(DefinedPlace {
                    ty: Type::ClassLiteral(ClassLiteral::Static(class_literal)),
                    definedness: Definedness::AlwaysDefined,
                    ..
                }) => Ok(Some(class_literal)),
                Place::Defined(DefinedPlace {
                    ty: Type::ClassLiteral(ClassLiteral::Static(class_literal)),
                    definedness: Definedness::PossiblyUndefined,
                    ..
                }) => Err(KnownClassLookupError::ClassPossiblyUnbound {
                    class_literal,
                    third_party,
                }),
                Place::Defined(DefinedPlace { ty: found_type, .. }) => {
                    Err(KnownClassLookupError::SymbolNotAClass {
                        found_type,
                        third_party,
                    })
                }
                Place::Undefined => Err(KnownClassLookupError::ClassNotFound { third_party }),
            };

            if let Err(lookup_error) = result {
                if matches!(
                    lookup_error,
                    KnownClassLookupError::ClassPossiblyUnbound { .. }
                ) {
                    tracing::info!("{}", lookup_error.display(db, env, class));
                } else {
                    tracing::info!(
                        "{}. Falling back to `Unknown` for the symbol instead.",
                        lookup_error.display(db, env, class)
                    );
                }
            }

            result
        }

        known_class_to_class_literal(db, KnownClassArgument::new(db, self, env.program(db)))
    }

    /// Look up a [`KnownClass`] in its canonical module and return a [`Type`] representing that
    /// class literal.
    ///
    /// If the class cannot be found, a debug-level log message will be emitted stating this.
    pub(crate) fn try_to_class_literal<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<StaticClassLiteral<'db>> {
        match self.lookup_class_literal(db, env) {
            Ok(class_literal) => class_literal,
            Err(KnownClassLookupError::ClassPossiblyUnbound { class_literal, .. }) => {
                Some(class_literal)
            }
            Err(
                KnownClassLookupError::ClassNotFound { .. }
                | KnownClassLookupError::SymbolNotAClass { .. },
            ) => None,
        }
    }

    /// Look up a [`KnownClass`] in its canonical module and return a [`Type`] representing that
    /// class literal.
    ///
    /// If the class cannot be found, a debug-level log message will be emitted stating this.
    pub(crate) fn to_class_literal<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        self.try_to_class_literal(db, env)
            .map(|class| Type::ClassLiteral(ClassLiteral::Static(class)))
            .unwrap_or_else(Type::unknown)
    }

    /// Look up a [`KnownClass`] in its canonical module and return a [`Type`] representing that class
    /// and all possible subclasses of the class.
    ///
    /// If the class cannot be found, a debug-level log message will be emitted stating this.
    pub fn to_subclass_of<'db>(self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Type<'db> {
        self.to_class_literal(db, env)
            .to_class_type(db)
            .map(|class| SubclassOfType::from(db, env, class))
            .unwrap_or_else(SubclassOfType::subclass_of_unknown)
    }

    pub(crate) fn to_specialized_subclass_of<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        specialization: &[Type<'db>],
    ) -> Type<'db> {
        self.to_specialized_class_type(db, env, specialization)
            .map(|class_type| SubclassOfType::from(db, env, class_type))
            .unwrap_or_else(SubclassOfType::subclass_of_unknown)
    }

    /// Return `true` if this symbol can be resolved to a class definition `class` in its canonical
    /// module, *and* `class` is a subclass of `other`.
    pub(crate) fn is_subclass_of<'db>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: ClassType<'db>,
    ) -> bool {
        self.lookup_class_literal(db, env)
            .is_ok_and(|class| class.is_some_and(|class| class.is_subclass_of(db, other)))
    }

    pub(crate) fn when_subclass_of<'db, 'c>(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        other: ClassType<'db>,
        constraints: &'c ConstraintSetBuilder<'db>,
    ) -> ConstraintSet<'db, 'c> {
        ConstraintSet::from_bool(constraints, self.is_subclass_of(db, env, other))
    }

    /// Returns whether this class is provided by a third-party package.
    pub(in crate::types) fn is_third_party(self) -> bool {
        // The Python version only affects which of our bundled stubs defines
        // a class (e.g. `typing` or `typing_extensions`).
        self.canonical_module(PythonVersion::latest_ty())
            .is_third_party()
    }

    /// Return the module in which we should look up the definition for this class
    fn canonical_module(self, python_version: PythonVersion) -> KnownModule {
        match self {
            Self::Bool
            | Self::Object
            | Self::Bytes
            | Self::Bytearray
            | Self::Memoryview
            | Self::Range
            | Self::Type
            | Self::Int
            | Self::Float
            | Self::Complex
            | Self::Str
            | Self::List
            | Self::Tuple
            | Self::Set
            | Self::FrozenSet
            | Self::Dict
            | Self::BaseException
            | Self::BaseExceptionGroup
            | Self::Exception
            | Self::Warning
            | Self::NotImplementedError
            | Self::ExceptionGroup
            | Self::Staticmethod
            | Self::Classmethod
            | Self::Slice
            | Self::Super
            | Self::Property => KnownModule::Builtins,
            Self::VersionInfo => KnownModule::Sys,
            Self::ABCMeta => KnownModule::Abc,
            Self::Enum
            | Self::EnumProperty
            | Self::EnumType
            | Self::Auto
            | Self::Member
            | Self::Nonmember
            | Self::StrEnum
            | Self::IntEnum
            | Self::Flag
            | Self::IntFlag => KnownModule::Enum,
            Self::GenericAlias
            | Self::ModuleType
            | Self::FunctionType
            | Self::MethodType
            | Self::GeneratorType
            | Self::AsyncGeneratorType
            | Self::CoroutineType
            | Self::MethodWrapperType
            | Self::UnionType
            | Self::BuiltinFunctionType
            | Self::EllipsisType
            | Self::NotImplementedType
            | Self::WrapperDescriptorType
            | Self::MemberDescriptorType
            | Self::GetSetDescriptorType => KnownModule::Types,
            Self::NoneType | Self::SupportsKeysAndGetItem => KnownModule::Typeshed,
            Self::Awaitable
            | Self::Coroutine
            | Self::Generator
            | Self::AsyncGenerator
            | Self::SpecialForm
            | Self::TypeVar
            | Self::StdlibAlias
            | Self::Iterable
            | Self::Iterator
            | Self::AsyncIterator
            | Self::AbstractSet
            | Self::MutableSet
            | Self::Sequence
            | Self::MutableSequence
            | Self::Mapping
            | Self::MutableMapping
            | Self::ProtocolMeta
            | Self::ParamSpec
            | Self::Hashable
            | Self::SupportsIndex => KnownModule::Typing,
            Self::ExtensionsDoc
            | Self::ExtensionsTypeAliasType
            | Self::ExtensionsTypeVar
            | Self::ExtensionsTypeVarTuple
            | Self::ExtensionsParamSpec
            | Self::ParamSpecArgs
            | Self::ParamSpecKwargs
            | Self::Deprecated
            | Self::ExtensionTypedDictFallback
            | Self::NewType => KnownModule::TypingExtensions,
            Self::TypeAliasType => {
                if python_version >= PythonVersion::PY312 {
                    KnownModule::Typing
                } else {
                    KnownModule::TypingExtensions
                }
            }
            Self::TypeVarTuple => {
                if python_version >= PythonVersion::PY311 {
                    KnownModule::Typing
                } else {
                    KnownModule::TypingExtensions
                }
            }
            Self::Sentinel => {
                if python_version >= PythonVersion::PY315 {
                    KnownModule::Builtins
                } else {
                    KnownModule::TypingExtensions
                }
            }
            Self::NoDefaultType => {
                // typing_extensions has a 3.13+ re-export for the `typing.NoDefault`
                // singleton, but not for `typing._NoDefaultType`. So we need to switch
                // to `typing._NoDefaultType` for newer versions:
                if python_version >= PythonVersion::PY313 {
                    KnownModule::Typing
                } else {
                    KnownModule::TypingExtensions
                }
            }
            Self::ChainMap
            | Self::Counter
            | Self::DefaultDict
            | Self::Deque
            | Self::OrderedDict => KnownModule::Collections,
            Self::Field | Self::KwOnly => KnownModule::Dataclasses,
            Self::NamedTupleFallback | Self::TypedDictFallback => KnownModule::TypeCheckerInternals,
            Self::NamedTupleLike
            | Self::ConstraintSet
            | Self::ConstraintSetSolution
            | Self::GenericContext
            | Self::Specialization
            | Self::TyExtensionsAsyncIterable
            | Self::TyExtensionsAsyncIterator
            | Self::TyExtensionsIterable
            | Self::TyExtensionsIterator => KnownModule::TyExtensionsInternal,
            Self::Template => KnownModule::Templatelib,
            Self::Path => KnownModule::Pathlib,
            Self::FunctoolsPartial => KnownModule::Functools,
            Self::UnittestTestCase => KnownModule::UnittestCase,
            Self::AnnotatedDoc => KnownModule::AnnotatedDocMain,
            Self::DjangoModel => KnownModule::DjangoDbModelsBase,
            Self::DjangoField | Self::DjangoDateField => KnownModule::DjangoDbModelsFields,
            Self::DjangoForeignKey => KnownModule::DjangoDbModelsFieldsRelated,
            Self::DjangoModelForm => KnownModule::DjangoFormsModels,
            Self::DjangoModelSerializer => KnownModule::RestFrameworkSerializers,
            Self::FactoryMetaClass => KnownModule::FactoryBase,
            Self::PydanticBaseModel => KnownModule::PydanticMain,
            Self::PydanticBaseSettings | Self::PydanticSettingsConfigDict => {
                KnownModule::PydanticSettingsMain
            }
            Self::PydanticConfigDict => KnownModule::PydanticConfig,
            Self::PydanticRootModel => KnownModule::PydanticRootModel,
            Self::PydanticStrict => KnownModule::PydanticTypes,
            Self::PytestLocalPath => KnownModule::PytestPyPath,
            Self::PytestParametrizeMarkDecorator => KnownModule::PytestMarkStructures,
            Self::SqlModelSqlModel => KnownModule::SqlModelMain,
        }
    }

    /// Is this class a singleton class?
    ///
    /// A singleton class is a class where it is known that only one instance can ever exist at runtime.
    pub(crate) fn is_singleton(self) -> bool {
        self.properties().contains(Properties::SINGLETON)
    }

    pub(crate) fn try_from_file_and_name(
        db: &dyn Db,
        file: ImportingFile<'_>,
        class_name: &str,
    ) -> Option<Self> {
        // We assert that this match is exhaustive over the right-hand side in the unit test
        // `known_class_roundtrip_from_str()`
        let candidates: &[Self] = match class_name {
            "bool" => &[Self::Bool],
            "object" => &[Self::Object],
            "bytes" => &[Self::Bytes],
            "bytearray" => &[Self::Bytearray],
            "memoryview" => &[Self::Memoryview],
            "tuple" => &[Self::Tuple],
            "range" => &[Self::Range],
            "type" => &[Self::Type],
            "int" => &[Self::Int],
            "float" => &[Self::Float],
            "complex" => &[Self::Complex],
            "str" => &[Self::Str],
            "set" => &[Self::Set],
            "frozenset" => &[Self::FrozenSet],
            "dict" => &[Self::Dict],
            "list" => &[Self::List],
            "slice" => &[Self::Slice],
            "property" => &[Self::Property, Self::EnumProperty],
            "BaseException" => &[Self::BaseException],
            "BaseExceptionGroup" => &[Self::BaseExceptionGroup],
            "Exception" => &[Self::Exception],
            "Warning" => &[Self::Warning],
            "NotImplementedError" => &[Self::NotImplementedError],
            "ExceptionGroup" => &[Self::ExceptionGroup],
            "staticmethod" => &[Self::Staticmethod],
            "classmethod" => &[Self::Classmethod],
            "Awaitable" => &[Self::Awaitable],
            "Coroutine" => &[Self::Coroutine],
            "Generator" => &[Self::Generator],
            "AsyncGenerator" => &[Self::AsyncGenerator],
            "deprecated" => &[Self::Deprecated],
            "GenericAlias" => &[Self::GenericAlias],
            "NoneType" => &[Self::NoneType],
            "SupportsKeysAndGetItem" => &[Self::SupportsKeysAndGetItem],
            "ModuleType" => &[Self::ModuleType],
            "GeneratorType" => &[Self::GeneratorType],
            "AsyncGeneratorType" => &[Self::AsyncGeneratorType],
            "CoroutineType" => &[Self::CoroutineType],
            "FunctionType" => &[Self::FunctionType],
            "MethodType" => &[Self::MethodType],
            "UnionType" => &[Self::UnionType],
            "MethodWrapperType" => &[Self::MethodWrapperType],
            "WrapperDescriptorType" => &[Self::WrapperDescriptorType],
            "MemberDescriptorType" => &[Self::MemberDescriptorType],
            "GetSetDescriptorType" => &[Self::GetSetDescriptorType],
            "BuiltinFunctionType" => &[Self::BuiltinFunctionType],
            "NewType" => &[Self::NewType],
            "TypeAliasType" => &[Self::TypeAliasType, Self::ExtensionsTypeAliasType],
            "TypeVar" => &[Self::TypeVar, Self::ExtensionsTypeVar],
            "Iterable" => &[Self::Iterable, Self::TyExtensionsIterable],
            "Iterator" => &[Self::Iterator, Self::TyExtensionsIterator],
            "AsyncIterable" => &[Self::TyExtensionsAsyncIterable],
            "AsyncIterator" => &[Self::AsyncIterator, Self::TyExtensionsAsyncIterator],
            "AbstractSet" => &[Self::AbstractSet],
            "MutableSet" => &[Self::MutableSet],
            "Sequence" => &[Self::Sequence],
            "MutableSequence" => &[Self::MutableSequence],
            "Mapping" => &[Self::Mapping],
            "MutableMapping" => &[Self::MutableMapping],
            "ParamSpec" => &[Self::ParamSpec, Self::ExtensionsParamSpec],
            "ParamSpecArgs" => &[Self::ParamSpecArgs],
            "ParamSpecKwargs" => &[Self::ParamSpecKwargs],
            // On Python 3.10, both candidates resolve to `typing_extensions`. Prefer the
            // backport-aware variant so that we recognize features such as `default`.
            "TypeVarTuple" => &[Self::ExtensionsTypeVarTuple, Self::TypeVarTuple],
            "sentinel" => &[Self::Sentinel],
            "ChainMap" => &[Self::ChainMap],
            "Counter" => &[Self::Counter],
            "defaultdict" => &[Self::DefaultDict],
            "deque" => &[Self::Deque],
            "OrderedDict" => &[Self::OrderedDict],
            "_Alias" => &[Self::StdlibAlias],
            "_SpecialForm" => &[Self::SpecialForm],
            "_NoDefaultType" => &[Self::NoDefaultType],
            "Hashable" => &[Self::Hashable],
            "SupportsIndex" => &[Self::SupportsIndex],
            "Enum" => &[Self::Enum],
            "EnumMeta" => &[Self::EnumType],
            "EnumType" if file.python_version(db) >= PythonVersion::PY311 => &[Self::EnumType],
            "StrEnum" if file.python_version(db) >= PythonVersion::PY311 => &[Self::StrEnum],
            "IntEnum" => &[Self::IntEnum],
            "Flag" => &[Self::Flag],
            "IntFlag" => &[Self::IntFlag],
            "auto" => &[Self::Auto],
            "member" => &[Self::Member],
            "nonmember" => &[Self::Nonmember],
            "ABCMeta" => &[Self::ABCMeta],
            "super" => &[Self::Super],
            "_version_info" => &[Self::VersionInfo],
            "EllipsisType" => &[Self::EllipsisType],
            "NotImplementedType" => &[Self::NotImplementedType],
            "Field" => &[Self::Field, Self::DjangoField],
            "DateField" => &[Self::DjangoDateField],
            "ForeignKey" => &[Self::DjangoForeignKey],
            "FactoryMetaClass" => &[Self::FactoryMetaClass],
            "KW_ONLY" => &[Self::KwOnly],
            "NamedTupleFallback" => &[Self::NamedTupleFallback],
            "NamedTupleLike" => &[Self::NamedTupleLike],
            "ConstraintSet" => &[Self::ConstraintSet],
            "ConstraintSetSolution" => &[Self::ConstraintSetSolution],
            "GenericContext" => &[Self::GenericContext],
            "Specialization" => &[Self::Specialization],
            "TypedDictFallback" => &[Self::TypedDictFallback],
            "Template" => &[Self::Template],
            "Path" => &[Self::Path],
            "partial" => &[Self::FunctoolsPartial],
            "_ProtocolMeta" => &[Self::ProtocolMeta],
            "_TypedDict" => &[Self::ExtensionTypedDictFallback],
            "TestCase" => &[Self::UnittestTestCase],
            "Doc" => &[Self::AnnotatedDoc, Self::ExtensionsDoc],
            "Model" => &[Self::DjangoModel],
            "ModelForm" => &[Self::DjangoModelForm],
            "ModelSerializer" => &[Self::DjangoModelSerializer],
            "BaseModel" => &[Self::PydanticBaseModel],
            "BaseSettings" => &[Self::PydanticBaseSettings],
            "ConfigDict" => &[Self::PydanticConfigDict],
            "SettingsConfigDict" => &[Self::PydanticSettingsConfigDict],
            "RootModel" => &[Self::PydanticRootModel],
            "Strict" => &[Self::PydanticStrict],
            "LocalPath" => &[Self::PytestLocalPath],
            "_ParametrizeMarkDecorator" => &[Self::PytestParametrizeMarkDecorator],
            "SQLModel" => &[Self::SqlModelSqlModel],
            _ => return None,
        };

        let module = file_to_module(db, file.resolver_file(db))?.known(db)?;
        let python_version = file.python_version(db);
        candidates
            .iter()
            .copied()
            .find(|&candidate| candidate.check_module(python_version, module))
    }

    /// Return `true` if the module of `self` matches `module`
    fn check_module(self, python_version: PythonVersion, module: KnownModule) -> bool {
        match self {
            Self::Bool
            | Self::Object
            | Self::Bytes
            | Self::Bytearray
            | Self::Memoryview
            | Self::Range
            | Self::Type
            | Self::Int
            | Self::Float
            | Self::Complex
            | Self::Str
            | Self::List
            | Self::Tuple
            | Self::Set
            | Self::FrozenSet
            | Self::Dict
            | Self::Slice
            | Self::Property
            | Self::GenericAlias
            | Self::ChainMap
            | Self::Counter
            | Self::DefaultDict
            | Self::Deque
            | Self::OrderedDict
            | Self::ModuleType
            | Self::VersionInfo
            | Self::BaseException
            | Self::Exception
            | Self::Warning
            | Self::NotImplementedError
            | Self::ExceptionGroup
            | Self::EllipsisType
            | Self::BaseExceptionGroup
            | Self::Staticmethod
            | Self::Classmethod
            | Self::FunctionType
            | Self::MethodType
            | Self::MethodWrapperType
            | Self::Enum
            | Self::EnumProperty
            | Self::EnumType
            | Self::Auto
            | Self::Member
            | Self::Nonmember
            | Self::StrEnum
            | Self::IntEnum
            | Self::Flag
            | Self::IntFlag
            | Self::ABCMeta
            | Self::Super
            | Self::NotImplementedType
            | Self::UnionType
            | Self::GeneratorType
            | Self::AsyncGeneratorType
            | Self::CoroutineType
            | Self::WrapperDescriptorType
            | Self::MemberDescriptorType
            | Self::GetSetDescriptorType
            | Self::BuiltinFunctionType
            | Self::Field
            | Self::KwOnly
            | Self::NamedTupleFallback
            | Self::SupportsKeysAndGetItem
            | Self::TypedDictFallback
            | Self::ExtensionTypedDictFallback
            | Self::TypeVar
            | Self::ExtensionsTypeVar
            | Self::ParamSpec
            | Self::ExtensionsParamSpec
            | Self::TypeVarTuple
            | Self::ExtensionsTypeVarTuple
            | Self::TypeAliasType
            | Self::ExtensionsTypeAliasType
            | Self::Sentinel
            | Self::NamedTupleLike
            | Self::ConstraintSet
            | Self::ConstraintSetSolution
            | Self::GenericContext
            | Self::Specialization
            | Self::TyExtensionsAsyncIterable
            | Self::TyExtensionsAsyncIterator
            | Self::TyExtensionsIterable
            | Self::TyExtensionsIterator
            | Self::Awaitable
            | Self::Coroutine
            | Self::Generator
            | Self::AsyncGenerator
            | Self::Template
            | Self::Path
            | Self::FunctoolsPartial
            | Self::UnittestTestCase
            | Self::AnnotatedDoc
            | Self::ExtensionsDoc
            | Self::DjangoModel
            | Self::DjangoField
            | Self::DjangoDateField
            | Self::DjangoForeignKey
            | Self::DjangoModelForm
            | Self::DjangoModelSerializer
            | Self::FactoryMetaClass
            | Self::PydanticBaseModel
            | Self::PydanticBaseSettings
            | Self::PydanticConfigDict
            | Self::PydanticSettingsConfigDict
            | Self::PydanticRootModel
            | Self::PydanticStrict
            | Self::PytestLocalPath
            | Self::PytestParametrizeMarkDecorator
            | Self::SqlModelSqlModel => module == self.canonical_module(python_version),

            // no equivalent class exists in typing_extensions, nor ever will
            Self::StdlibAlias => module == self.canonical_module(python_version),

            Self::NoneType => matches!(module, KnownModule::Typeshed | KnownModule::Types),

            Self::SpecialForm
            | Self::NoDefaultType
            | Self::Hashable
            | Self::SupportsIndex
            | Self::ParamSpecArgs
            | Self::ParamSpecKwargs
            | Self::Iterable
            | Self::Iterator
            | Self::AsyncIterator
            | Self::AbstractSet
            | Self::MutableSet
            | Self::Sequence
            | Self::MutableSequence
            | Self::Mapping
            | Self::MutableMapping
            | Self::ProtocolMeta
            | Self::NewType => {
                matches!(module, KnownModule::Typing | KnownModule::TypingExtensions)
            }

            Self::Deprecated => matches!(
                module,
                KnownModule::Warnings | KnownModule::TypingExtensions
            ),
        }
    }

    /// Evaluate a call to this known class, emit any diagnostics that are necessary
    /// as a result of the call, and return the type that results from the call.
    pub(crate) fn check_call<'db>(
        self,
        context: &InferContext<'db, '_>,
        index: &SemanticIndex<'db>,
        overload: &mut Binding<'db>,
        call_expression: &ast::ExprCall,
    ) {
        let db = context.db();
        let scope = context.scope();
        let module = context.module();

        match self {
            KnownClass::Super => {
                // Handle the case where `super()` is called with no arguments.
                // In this case, we need to infer the two arguments:
                //   1. The nearest enclosing class
                //   2. The first parameter of the current function (typically `self` or `cls`)
                match overload.parameter_types() {
                    [] => {
                        let Some(enclosing_class) =
                            nearest_enclosing_class(context.db(), index, scope)
                        else {
                            BoundSuperError::UnavailableImplicitArguments
                                .report_diagnostic(context, call_expression.into());
                            overload.set_return_type(Type::unknown());
                            return;
                        };

                        // Check if the enclosing class is a `NamedTuple`, which forbids the use of `super()`.
                        if CodeGeneratorKind::NamedTuple
                            .matches(context.db(), enclosing_class.into())
                        {
                            if let Some(builder) = context
                                .report_lint(&SUPER_CALL_IN_NAMED_TUPLE_METHOD, call_expression)
                            {
                                builder.into_diagnostic(format_args!(
                                    "Cannot use `super()` in a method of NamedTuple class `{}`",
                                    enclosing_class.name(db)
                                ));
                            }
                            overload.set_return_type(Type::unknown());
                            return;
                        }

                        // The type of the first parameter if the given scope is function-like (i.e. function or lambda).
                        // `None` if the scope is not function-like, or has no parameters.
                        let first_param = match scope.node(db) {
                            NodeWithScopeKind::Function(f) => {
                                f.node(module).parameters.iter().next()
                            }
                            NodeWithScopeKind::Lambda(l) => l
                                .node(module)
                                .parameters
                                .as_ref()
                                .into_iter()
                                .flatten()
                                .next(),
                            _ => None,
                        };

                        let Some(first_param) = first_param else {
                            BoundSuperError::UnavailableImplicitArguments
                                .report_diagnostic(context, call_expression.into());
                            overload.set_return_type(Type::unknown());
                            return;
                        };

                        let definition = index.expect_single_definition(db, first_param);
                        let first_param = binding_type(context.db(), definition);

                        let bound_super = BoundSuperType::build(
                            db,
                            context.program_environment(),
                            Type::ClassLiteral(ClassLiteral::Static(enclosing_class)),
                            first_param,
                        )
                        .unwrap_or_else(|err| {
                            err.report_diagnostic(context, call_expression.into());
                            Type::unknown()
                        });

                        overload.set_return_type(bound_super);
                    }
                    [Some(pivot_class_type), Some(owner_type)] => {
                        // Check if the enclosing class is a `NamedTuple`, which forbids the use of `super()`.
                        if let Some(enclosing_class) =
                            nearest_enclosing_class(context.db(), index, scope)
                        {
                            if CodeGeneratorKind::NamedTuple
                                .matches(context.db(), enclosing_class.into())
                            {
                                if let Some(builder) = context
                                    .report_lint(&SUPER_CALL_IN_NAMED_TUPLE_METHOD, call_expression)
                                {
                                    builder.into_diagnostic(format_args!(
                                        "Cannot use `super()` in a method of NamedTuple class `{}`",
                                        enclosing_class.name(db)
                                    ));
                                }
                                overload.set_return_type(Type::unknown());
                                return;
                            }
                        }

                        let bound_super = BoundSuperType::build(
                            db,
                            context.program_environment(),
                            *pivot_class_type,
                            *owner_type,
                        )
                        .unwrap_or_else(|err| {
                            err.report_diagnostic(context, call_expression.into());
                            Type::unknown()
                        });
                        overload.set_return_type(bound_super);
                    }
                    _ => {}
                }
            }

            KnownClass::Deprecated => {
                // Parsing something of the form:
                //
                // @deprecated("message")
                // @deprecated("message", category = DeprecationWarning, stacklevel = 1)
                //
                // "Static type checker behavior is not affected by the category and stacklevel arguments"
                // so we only need the message and can ignore everything else. The message is mandatory,
                // must be a LiteralString, and always comes first.
                //
                // We aren't guaranteed to know the static value of a LiteralString, so we need to
                // accept that sometimes we will fail to include the message.
                //
                // We don't do any serious validation/diagnostics here, as the signature for this
                // is included in `Type::bindings`.
                //
                // See: <https://typing.python.org/en/latest/spec/directives.html#deprecated>
                let [Some(message), ..] = overload.parameter_types() else {
                    // Checking in Type::bindings will complain about this for us
                    return;
                };

                overload.set_return_type(Type::KnownInstance(KnownInstanceType::Deprecated(
                    DeprecatedInstance {
                        message: message.as_string_literal(),
                    },
                )));
            }

            _ => {}
        }
    }
}

#[salsa::interned(heap_size=ruff_memory_usage::heap_size)]
struct KnownClassArgument {
    #[returns(copy)]
    class: KnownClass,

    #[returns(copy)]
    program: Program<'db>,
}

/// Enumeration of ways in which looking up a [`KnownClass`] in its canonical module could fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum KnownClassLookupError<'db> {
    /// There is no symbol by that name in the expected module.
    ClassNotFound { third_party: bool },
    /// There is a symbol by that name in the expected module, but it's not a class.
    SymbolNotAClass {
        found_type: Type<'db>,
        third_party: bool,
    },
    /// There is a symbol by that name in the expected module, and it's a class definition, but it's
    /// possibly unbound.
    ClassPossiblyUnbound {
        class_literal: StaticClassLiteral<'db>,
        third_party: bool,
    },
}

impl<'db> KnownClassLookupError<'db> {
    const fn is_third_party(self) -> bool {
        match self {
            Self::ClassNotFound { third_party }
            | Self::SymbolNotAClass { third_party, .. }
            | Self::ClassPossiblyUnbound { third_party, .. } => third_party,
        }
    }

    fn display<'env>(
        self,
        db: &'db dyn Db,
        env: &'env ProgramEnvironment<'db>,
        class: KnownClass,
    ) -> impl std::fmt::Display + 'env {
        std::fmt::from_fn(move |f| {
            let python_version = env.python_version(db);
            let class = class.display(python_version);
            let location = if self.is_third_party() {
                ""
            } else {
                " in typeshed"
            };

            match self {
                KnownClassLookupError::ClassNotFound { .. } => write!(
                    f,
                    "Could not find class `{class}`{location} on Python {python_version}",
                ),
                KnownClassLookupError::SymbolNotAClass { found_type, .. } => write!(
                    f,
                    "Error looking up `{class}`{location}: \
                    expected to find a class definition \
                    on Python {python_version}, \
                    but found a symbol of type `{found_type}` instead",
                    found_type = found_type.display(db, env),
                ),
                KnownClassLookupError::ClassPossiblyUnbound { .. } => write!(
                    f,
                    "Error looking up `{class}`{location} \
                    on Python {python_version}: expected \
                    to find a fully bound symbol, \
                    but found one that is possibly unbound",
                ),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::{TestDbBuilder, setup_db};
    use crate::types::ClassBase;
    use strum::IntoEnumIterator;
    use ty_module_resolver::resolve_module_confident;
    use ty_python_core::TestProgramDb as _;
    use ty_python_core::program::Program;

    #[test]
    fn known_class_roundtrip_from_str() {
        let db = TestDbBuilder::new()
            .with_python_version(PythonVersion::latest_preview())
            .build()
            .expect("valid TestDb setup");
        let python_version = db.python_version();
        let resolver_environment = db.program_environment().resolver_environment(&db);
        for class in KnownClass::iter() {
            if class.canonical_module(python_version).is_third_party() {
                continue;
            }
            let class_name = class.name(python_version);
            let class_module = resolve_module_confident(
                &db,
                resolver_environment,
                &class.canonical_module(python_version).name(),
            )
            .unwrap();

            assert_eq!(
                KnownClass::try_from_file_and_name(
                    &db,
                    ImportingFile::File(class_module.file(&db).unwrap(), resolver_environment),
                    class_name
                ),
                Some(class),
                "`KnownClass::candidate_from_str` appears to be missing a case for `{class_name}`"
            );
        }
    }

    #[test]
    fn known_class_doesnt_fallback_to_unknown_unexpectedly_on_latest_version() {
        let db = TestDbBuilder::new()
            .with_python_version(PythonVersion::latest_ty())
            .build()
            .expect("valid TestDb setup");

        let python_version = db.python_version();
        let env = db.program_environment();
        for class in KnownClass::iter() {
            if class.canonical_module(python_version).is_third_party() {
                continue;
            }
            // Check the class can be looked up successfully
            class.try_to_class_literal(&db, &env).unwrap();

            // We can't call `KnownClass::Tuple.to_instance()`;
            // there are assertions to ensure that we always call `Type::homogeneous_tuple()`
            // or `Type::heterogeneous_tuple()` instead.`
            if class != KnownClass::Tuple {
                assert_ne!(
                    class.to_instance(&db, &env),
                    Type::unknown(),
                    "Unexpectedly fell back to `Unknown` for `{class:?}`"
                );
            }
        }
    }

    #[test]
    fn known_class_doesnt_fallback_to_unknown_unexpectedly_on_low_python_version() {
        let db = setup_db();

        // First, collect the `KnownClass` variants
        // and sort them according to the version they were added in.
        // This makes the test far faster as it minimizes the number of times
        // we need to change the Python version in the loop.
        let python_version = db.python_version();
        let mut classes: Vec<(KnownClass, PythonVersion)> = KnownClass::iter()
            .filter(|class| !class.canonical_module(python_version).is_third_party())
            .map(|class| {
                let version_added = match class {
                    KnownClass::Template => PythonVersion::PY314,
                    KnownClass::UnionType | KnownClass::KwOnly => PythonVersion::PY310,
                    KnownClass::BaseExceptionGroup | KnownClass::ExceptionGroup => {
                        PythonVersion::PY311
                    }
                    KnownClass::TypeVarTuple => PythonVersion::PY311,
                    KnownClass::GenericAlias => PythonVersion::PY39,
                    KnownClass::EnumProperty
                    | KnownClass::Member
                    | KnownClass::Nonmember
                    | KnownClass::StrEnum => PythonVersion::PY311,
                    _ => PythonVersion::PY37,
                };
                (class, version_added)
            })
            .collect();

        classes.sort_unstable_by_key(|(_, version)| *version);

        let mut program = db.program();
        let mut settings = db.program_settings().clone();

        for (class, version_added) in classes {
            if version_added != settings.python_version.version {
                settings.python_version.version = version_added;
                program = Program::from_settings(&db, &settings);
            }

            // Check the class can be looked up successfully
            let env = ProgramEnvironment::from_program(program);
            class.try_to_class_literal(&db, &env).unwrap();

            // We can't call `KnownClass::Tuple.to_instance()`;
            // there are assertions to ensure that we always call `Type::homogeneous_tuple()`
            // or `Type::heterogeneous_tuple()` instead.`
            if class != KnownClass::Tuple {
                assert_ne!(
                    class.to_instance(&db, &env),
                    Type::unknown(),
                    "Unexpectedly fell back to `Unknown` for `{class:?}` on Python {version_added}"
                );
            }
        }
    }

    // `Type::is_coroutine` skips the MRO walk for known stdlib classes. If we add a
    // `Coroutine` subclass to `KnownClass` without updating that shortcut,
    // `unused-coroutine` will silently stop flagging instances of that class.
    #[test]
    fn known_class_coroutine_check_matches_mro() {
        let db = TestDbBuilder::new()
            .with_python_version(PythonVersion::latest_ty())
            .build()
            .expect("valid TestDb setup");
        let env = db.program_environment();

        for class in KnownClass::iter() {
            if class.is_third_party() {
                continue;
            }

            let literal = class.try_to_class_literal(&db, &env).unwrap();
            let instance = Type::instance(&db, &env, literal.default_specialization(&db));
            let coroutine_in_mro = literal
                .iter_mro(&db, None)
                .filter_map(ClassBase::into_class)
                .any(|base| base.is_known(&db, KnownClass::Coroutine));
            assert_eq!(instance.is_coroutine(&db), coroutine_in_mro, "{class:?}");
        }
    }
}
