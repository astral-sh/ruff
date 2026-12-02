//! Conditional results of a recursive return. A reference alone cannot
//! distinguish testing an input, computing a new value, and returning the
//! input itself. Keep that information until the actual input is supplied.

use rustc_hash::{FxHashMap, FxHashSet};

use crate::types::infer::ReturnExpression;
use crate::types::{
    DivergentFlags, DivergentOrigin, DivergentType, Type, UnionType,
    any_over_type_including_alias_arguments,
};
use crate::{Db, ProgramEnvironment};
use ty_python_core::Truthiness;

/// A decision on a pending return or field. A missing arm passes the input
/// through. A short-circuit arm restricts it to the corresponding truth value.
/// The independent alternative is supplied even if evaluation skips the input.
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub(in crate::types) struct ReturnChoice<'db> {
    #[returns(copy)]
    input: DivergentType<'db>,
    #[returns(copy)]
    truthy: Option<Type<'db>>,
    #[returns(copy)]
    falsy: Option<Type<'db>>,
    #[returns(copy)]
    short: bool,
    #[returns(copy)]
    pub(super) independent: Type<'db>,
    #[returns(copy)]
    pub(super) expression: Option<ReturnExpression<'db>>,
}

impl<'db> Type<'db> {
    pub(in crate::types) fn bare_return(self) -> Option<DivergentType<'db>> {
        let d = self.as_divergent()?;
        match d.origin {
            DivergentOrigin::Return(a, _) if d == DivergentType::return_estimate(a) => Some(d),
            DivergentOrigin::Field(p, _) if d == DivergentType::field(p) => Some(d),
            _ => None,
        }
    }

    /// Identify an operand we can evaluate. For a calculation this returns
    /// one of its inputs for scheduling. Its value still requires the
    /// operation and every other input of that calculation.
    pub(in crate::types) fn calculation_input(self, db: &'db dyn Db) -> Option<DivergentType<'db>> {
        if let Self::Divergent(m) = self
            && let DivergentOrigin::Choice(c, _, true) = m.origin
            && !m.flags().contains(DivergentFlags::EXPLICIT_BOUND)
        {
            Some(c.input(db))
        } else {
            self.bare_return()
        }
    }

    /// Prefer a complete elementary decision when one already exists.
    pub(in crate::types) fn needs_return_calculation(self, db: &'db dyn Db) -> bool {
        match self {
            Self::Divergent(m) => {
                m.is_return_estimate()
                    && self.bare_return().is_none()
                    && !matches!(m.origin, DivergentOrigin::Choice(_, _, true))
            }
            // A disjunction of copies already expresses the dependency.
            // Capturing it as an opaque operation would lose the positive
            // edges, including evidence of an empty result.
            Self::Union(u) => {
                u.elements(db).iter().any(|v| v.is_return_estimate())
                    && !u.elements(db).iter().all(|v| v.bare_return().is_some())
            }
            _ => false,
        }
    }

    pub(in crate::types) fn delayed_response(
        self,
        db: &'db dyn Db,
        expression: ReturnExpression<'db>,
    ) -> Option<Self> {
        let mut source = expression
            .inputs(db)
            .find_map(|v| v.calculation_input(db))?;
        // A second group can use the result of a calculation before the
        // first group can supply all its inputs. Retain the calculation,
        // unless this would expand a recursive expression inside itself.
        if expression.any_operand(db, |v| {
            nested_expression(db, v).is_some_and(|child| child.same_site(db, expression))
        }) {
            return None;
        }
        let mut flags = source.waiting_for_return().attributes();
        if let Some(m) = self.as_divergent() {
            if m.is_required_input()
                && let Some(s) = expression
                    .inputs(db)
                    .filter_map(|v| v.calculation_input(db))
                    .find(|s| s.same_marker(m.source(db)))
            {
                source = s;
                flags.insert(DivergentFlags::STRICT);
            }
        }
        let c = ReturnChoice::new(db, source, None, None, false, Type::Never, Some(expression));
        Some(Self::Divergent(DivergentType {
            origin: DivergentOrigin::Choice(c, flags, true),
        }))
    }
}

fn nested_expression<'db>(db: &'db dyn Db, v: Type<'db>) -> Option<ReturnExpression<'db>> {
    let DivergentOrigin::Choice(c, _, true) = v.as_divergent()?.origin else {
        return None;
    };
    c.expression(db)
}

impl<'db> ReturnExpression<'db> {
    fn any_operand(self, db: &'db dyn Db, mut check: impl FnMut(Type<'db>) -> bool) -> bool {
        let mut seen = FxHashSet::default();
        let mut pending = vec![self];
        while let Some(e) = pending.pop() {
            for v in e.inputs(db) {
                if check(v) {
                    return true;
                }
                if let Some(child) = nested_expression(db, v)
                    && seen.insert(child)
                {
                    pending.push(child);
                }
            }
        }
        false
    }
}

impl<'db> DivergentType<'db> {
    pub(super) fn references(self, db: &'db dyn Db, owner: Self) -> bool {
        if self.source(db).same_marker(owner) {
            return true;
        }
        let DivergentOrigin::Choice(choice, _, true) = self.origin else {
            return false;
        };
        choice.expression(db).is_some_and(|expression| {
            expression.any_operand(db, |operand| {
                operand
                    .calculation_input(db)
                    .is_some_and(|input| input.same_marker(owner))
            })
        })
    }

    pub(super) fn trial_inputs(self, db: &'db dyn Db) -> Option<Vec<Self>> {
        let DivergentOrigin::Choice(choice, _, true) = self.origin else {
            return None;
        };
        let mut inputs = vec![choice.input(db)];
        if let Some(expression) = choice.expression(db)
            && expression.any_operand(db, |operand| {
                if let Some(input) = operand.calculation_input(db) {
                    inputs.push(input);
                }
                let Type::Divergent(marker) = operand else {
                    return false;
                };
                matches!(marker.origin, DivergentOrigin::Choice(nested, _, _) if nested.independent(db) != Type::Never)
            })
        {
            return None;
        }
        Some(inputs)
    }

    /// Feedback to the representative input alone cannot close a cycle
    /// when the calculation still needs another position.
    pub(super) fn has_other_inputs(self, db: &'db dyn Db) -> bool {
        let DivergentOrigin::Choice(c, _, _) = self.origin else {
            return false;
        };
        c.expression(db).is_some_and(|e| {
            e.any_operand(db, |v| {
                v.calculation_input(db).is_some_and(|k| k != c.input(db))
            })
        })
    }

    pub(in crate::types) fn source(self, db: &'db dyn Db) -> Self {
        if let DivergentOrigin::Choice(c, flags, _) = self.origin {
            let mut input = c.input(db);
            *input.attributes_mut() = flags;
            input
        } else {
            self
        }
    }
}

impl<'db> ReturnChoice<'db> {
    fn select(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        v: Type<'db>,
        yes: Option<Type<'db>>,
        no: Option<Type<'db>>,
        short: bool,
    ) -> Option<Type<'db>> {
        match v.try_bool(db, env).ok()? {
            Truthiness::AlwaysTrue => Some(yes.unwrap_or(v)),
            Truthiness::AlwaysFalse => Some(no.unwrap_or(v)),
            Truthiness::Uninhabited if v == Type::Never => Some(v),
            Truthiness::Ambiguous if yes.unwrap_or(v) == no.unwrap_or(v) => Some(yes.unwrap_or(v)),
            // In a short circuit, the filtered input precedes the other operand.
            // Two calls in a conditional can have the same type but different
            // truth values. An arm copying that type is then unfiltered.
            Truthiness::Ambiguous if short && no.is_none() => Some(UnionType::from_two_elements(
                db,
                env,
                v.short_circuit_value(db, env, false),
                yes?,
            )),
            Truthiness::Ambiguous if short && yes.is_none() => Some(UnionType::from_two_elements(
                db,
                env,
                v.short_circuit_value(db, env, true),
                no?,
            )),
            Truthiness::Ambiguous => Some(UnionType::from_two_elements(
                db,
                env,
                yes.unwrap_or(v),
                no.unwrap_or(v),
            )),
            Truthiness::Uninhabited => None,
        }
    }
}

impl<'db> Type<'db> {
    /// A supplied operand for ordinary Boolean evaluation. It can contain
    /// gradual values. A stored reference or open specialization still
    /// needs an input, even when its outer constructor is known.
    pub(in crate::types) fn truth_operand(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        !any_over_type_including_alias_arguments(db, env, self, |t| match t {
            Self::Union(_)
            | Self::Intersection(_)
            | Self::AlwaysTruthy
            | Self::AlwaysFalsy
            | Self::GenericAlias(_)
            | Self::ClassLiteral(_)
            | Self::NominalInstance(_)
            | Self::SubclassOf(_)
            | Self::ProtocolInstance(_) => false,
            _ => !(t.is_closed_return(db) || t == Self::any() || t == Self::unknown()),
        })
    }

    pub(in crate::types) fn short_circuit_value(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        truthy: bool,
    ) -> Self {
        crate::types::IntersectionBuilder::new(db, env)
            .add_positive(self)
            .add_negative(if truthy {
                Self::AlwaysFalsy
            } else {
                Self::AlwaysTruthy
            })
            .build()
    }

    pub(in crate::types) fn is_fixed_arm(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> bool {
        self.is_closed_return(db)
            || (!any_over_type_including_alias_arguments(db, env, self, |t| match t {
                Self::AlwaysTruthy | Self::AlwaysFalsy => false,
                Self::GenericAlias(g) => g.origin(db).known(db).is_none(),
                Self::ClassLiteral(c) => c.known(db).is_none(),
                Self::NominalInstance(i) => i.known_class(db).is_none(),
                Self::Union(_) | Self::Intersection(_) => false,
                t => !t.is_closed_return(db),
            }))
    }
    /// When either branch is possible, keep the supplied arm alongside
    /// the dependency. A region initializer or an unprojected result has
    /// no field identity yet. Reevaluate it to learn which input to use.
    pub(in crate::types) fn pending_union(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Self,
    ) -> Option<Self> {
        let m = self.as_divergent()?;
        if !m.is_return_estimate() || value == Self::Never || !value.is_fixed_arm(db, env) {
            return None;
        }
        if matches!(m.origin, DivergentOrigin::Recursive(..))
            || m.flags() == (DivergentFlags::FROM_RETURN | DivergentFlags::DEPENDENT)
        {
            return Some(Self::Divergent(m.waiting_for_return()));
        }
        if let Some(input) = self.bare_return() {
            let choice = ReturnChoice::new(db, input, None, None, false, value, None);
            return Some(Self::Divergent(DivergentType {
                origin: DivergentOrigin::Choice(
                    choice,
                    input.waiting_for_return().attributes(),
                    true,
                ),
            }));
        }
        self.with_prefix(db, env, value)
    }

    pub(in crate::types) fn with_prefix(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        value: Self,
    ) -> Option<Self> {
        if value == Self::Never {
            return Some(self);
        }
        if !value.is_fixed_arm(db, env) {
            return None;
        }
        let m = self.as_divergent()?;
        let DivergentOrigin::Choice(c, mut flags, true) = m.origin else {
            return None;
        };
        if flags.contains(DivergentFlags::EXPLICIT_BOUND) {
            return None;
        }
        let independent = UnionType::from_two_elements(db, env, value, c.independent(db));
        let c = ReturnChoice::new(
            db,
            c.input(db),
            c.truthy(db),
            c.falsy(db),
            c.short(db),
            independent,
            c.expression(db),
        );
        flags.remove(DivergentFlags::STRICT);
        Some(Self::Divergent(DivergentType {
            origin: DivergentOrigin::Choice(c, flags, true),
        }))
    }

    pub(in crate::types) fn pending_choice(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        condition: Self,
        truthy: Self,
        falsy: Self,
        short: bool,
    ) -> Option<Self> {
        let input = condition.as_divergent()?;
        if !self
            .as_divergent()?
            .source(db)
            .same_marker(input.source(db))
        {
            return None;
        }
        let arm = |t: Self| {
            if t == condition {
                Some(None)
            } else if t.is_fixed_arm(db, env) {
                Some(Some(t))
            } else {
                None
            }
        };
        let yes = arm(truthy)?;
        let no = arm(falsy)?;
        if yes.is_none() && no.is_none() && short {
            return Some(condition);
        }
        let mut expression = None;
        let mut independent = Self::Never;
        let (source, truthy, falsy) = match input.origin {
            DivergentOrigin::Return(a, _) if input == DivergentType::return_estimate(a) => {
                (input, yes, no)
            }
            DivergentOrigin::Field(p, _) if input == DivergentType::field(p) => (input, yes, no),
            DivergentOrigin::Choice(c, _, true)
                if !input.flags().contains(DivergentFlags::EXPLICIT_BOUND) =>
            {
                // Forwarding an arm preserves a dependency on the original
                // decision. If both arms compute new values, wait for the
                // intermediate condition itself. Collapsing the two tests
                // can hide feedback through another head.
                if yes.is_some() && no.is_some() {
                    return None;
                }
                expression = c.expression(db);
                // Compose only the same forwarding path with the same
                // restriction. Otherwise evaluate the outer operation on the
                // entire intermediate type, including its truth restrictions.
                let identity = c.truthy(db).is_none() && c.falsy(db).is_none();
                let same = short == c.short(db)
                    && c.truthy(db).is_none() == yes.is_none()
                    && c.falsy(db).is_none() == no.is_none();
                if !identity && !same {
                    return None;
                }
                if c.independent(db) != Type::Never {
                    if !short && (yes.is_none() || no.is_none()) {
                        return None;
                    }
                    independent = ReturnChoice::select(db, env, c.independent(db), yes, no, short)?;
                }
                let compose = |first, second| {
                    if let Some(v) = first {
                        Some(Some(ReturnChoice::select(db, env, v, yes, no, short)?))
                    } else {
                        Some(second)
                    }
                };
                (
                    c.input(db),
                    compose(c.truthy(db), yes)?,
                    compose(c.falsy(db), no)?,
                )
            }
            _ => return None,
        };
        let choice = ReturnChoice::new(db, source, truthy, falsy, short, independent, expression);
        let mut flags = source.waiting_for_return().attributes();
        if expression.is_none() && independent == Type::Never {
            flags.insert(DivergentFlags::STRICT);
        }
        Some(Self::Divergent(DivergentType {
            origin: DivergentOrigin::Choice(choice, flags, true),
        }))
    }

    pub(super) fn canonical_input(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        owner: Option<DivergentType<'db>>,
    ) -> Self {
        if let Self::Union(u) = self {
            let members = u.elements(db);
            let choice = members.iter().any(|t| {
                t.as_divergent()
                    .is_some_and(|m| matches!(m.origin, DivergentOrigin::Choice(..)))
            });
            // The operand of an intersection is only a bound on that
            // operand. If a calculation also feeds back here, let the
            // original operation apply its restriction to a gradual trial.
            // Forwarding the upper bound directly could admit any object.
            if let Some(key) = owner
                && self.only_return_estimates(db)
                && members.iter().any(|t| {
                    t.as_divergent()
                        .is_some_and(|m| m.is_named_calculation() && m.references(db, key))
                })
                && members.iter().any(|t| {
                    t.as_divergent()
                        .is_some_and(|m| m.same_marker(key) && m.neutral_input().is_some())
                })
            {
                return Self::Dynamic(crate::types::DynamicType::UndeterminedReturn(
                    key.recovered_return(),
                ));
            }
            if !choice {
                return self;
            }
            // A positive copy of this position supplies no alternative.
            // Remove just that copy before discarding any decision edges.
            let inputs = members
                .iter()
                .copied()
                .filter(|t| owner.is_none() || t.bare_return() != owner)
                .map(|ty| {
                    let Self::Divergent(m) = ty else { return ty };
                    if let DivergentOrigin::Choice(c, _, true) = m.origin
                        && c.independent(db) != Type::Never
                        && owner.is_some_and(|key| m.references(db, key))
                    {
                        return c.independent(db);
                    }
                    if m.has_other_inputs(db) {
                        ty
                    } else {
                        Self::Divergent(m.source(db))
                    }
                });
            return UnionType::from_elements_cycle_recovery(db, env, inputs);
        }
        if let Self::Divergent(m) = self
            && let DivergentOrigin::Choice(c, _, precise) = m.origin
        {
            let feedback = owner.is_some_and(|o| o.same_marker(c.input(db)));
            // A written alternative supplies an initial answer even when
            // only a later operand refers back to this position. That is
            // insufficient evidence to discard the other dependencies.
            if precise
                && c.independent(db) != Type::Never
                && owner.is_some_and(|key| m.references(db, key))
            {
                return c.independent(db);
            }
            if (!precise || feedback) && !m.has_other_inputs(db) {
                return Self::Divergent(m.source(db));
            }
        }
        self
    }
}

/// Truthiness can invoke user-defined methods. Track those reads and
/// leave the decision pending if one of them reenters an active cycle.
#[salsa::tracked(returns(copy), cycle_result=|_, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
fn supplied_choice<'db>(
    db: &'db dyn Db,
    program: crate::Program<'db>,
    choice: ReturnChoice<'db>,
    value: Type<'db>,
) -> Option<Type<'db>> {
    let env = ProgramEnvironment::from_program(program);
    let answer = if choice.truthy(db).is_none() && choice.falsy(db).is_none() {
        value
    } else {
        ReturnChoice::select(
            db,
            &env,
            value,
            choice.truthy(db),
            choice.falsy(db),
            choice.short(db),
        )?
    };
    Some(UnionType::from_two_elements(
        db,
        &env,
        choice.independent(db),
        answer,
    ))
}

/// Tasks with several independently pending operands can be evaluated in
/// dependency order. The tasks left over may depend on a different head or
/// be genuinely circular. This traversal makes no assumptions about them.
pub(super) fn supplied_returns<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    values: &mut [Type<'db>],
    index: impl Fn(Type<'db>) -> Option<usize>,
) {
    let choice = |v: Type<'db>| {
        let marker = v.as_divergent()?;
        if let DivergentOrigin::Choice(c, _, true) = marker.origin {
            Some(c)
        } else {
            None
        }
    };
    if !values.iter().any(|&v| choice(v).is_some()) {
        return;
    }
    // A result from another group can itself be a decision on a position
    // in this group. Give each such operation a separate task. Substitution
    // shares types across uses, never the truth value of separate calls.
    let output = values;
    let mut values = output.to_vec();
    let mut nested = FxHashMap::default();
    let mut i = 0;
    while i < values.len() {
        if let Some(e) = nested_expression(db, values[i]) {
            for arg in e.inputs(db).filter(|arg| choice(*arg).is_some()) {
                nested.entry(arg).or_insert_with(|| {
                    let task = values.len();
                    values.push(arg);
                    task
                });
            }
        }
        i += 1;
    }
    let index = |v| nested.get(&v).copied().or_else(|| index(v));
    let mut consumers = vec![Vec::new(); values.len()];
    let mut missing = vec![0; values.len()];
    let mut ready = Vec::new();
    for (i, &v) in values.iter().enumerate() {
        let mut need = |v: Type<'db>| {
            missing[i] += 1;
            if let Some(j) = index(v) {
                consumers[j].push(i);
            }
        };
        if let Some(c) = choice(v) {
            if let Some(chain) = c.expression(db) {
                for term in chain.inputs(db) {
                    if term.is_divergent() {
                        need(term);
                    }
                }
            } else {
                need(Type::Divergent(c.input(db)));
            }
        } else if v.bare_return().is_some() {
            need(v);
        } else if v.truth_operand(db, env) {
            ready.push(i);
        }
    }
    while let Some(i) = ready.pop() {
        for &j in &consumers[i] {
            missing[j] -= 1;
            if missing[j] != 0 {
                continue;
            }
            let out = if let Some(c) = choice(values[j]) {
                let argument = if let Some(chain) = c.expression(db) {
                    let Some(v) = chain.apply(db, |v| index(v).map(|i| values[i])) else {
                        continue;
                    };
                    v
                } else {
                    values[i]
                };
                let Some(out) = supplied_choice(db, env.program(db), c, argument) else {
                    continue;
                };
                if values[j]
                    .as_divergent()
                    .unwrap()
                    .flags()
                    .contains(DivergentFlags::EXPLICIT_BOUND)
                    && !out.is_fixed_arm(db, env)
                {
                    continue;
                }
                out
            } else {
                values[i]
            };
            values[j] = out;
            ready.push(j);
        }
    }
    output.copy_from_slice(&values[..output.len()]);
}
