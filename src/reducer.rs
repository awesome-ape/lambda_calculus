use std::collections::HashSet;
use crate::parser::Term;
use crate::utils;

/// Returns the set of free variables in a term.
pub fn fv(t: &Term) -> HashSet<String> {
    match t {
        Term::Variable(name) => {
            let mut vars = HashSet::new();
            vars.insert(name.clone());
            vars
        }

        Term::Abstraction(param, body) => {
            let mut vars = fv(body);
            vars.remove(param);
            vars
        }

        Term::Application(t1, t2) => {
            let mut vars = fv(t1);
            vars.extend(fv(t2));
            vars
        }
    }
}

/// Substitute: replace occurrences of `x` with `t1` inside `t2`.
/// Notation: t2 [x := t1]
pub fn substitute(x: &str, t1: &Term, t2: &Term) -> Term {
    match t2 {
        Term::Variable(name) => {
            if name == x {
                t1.clone()
            } else {
                t2.clone()
            }
        }

        Term::Application(left, right) => {
            Term::Application(
                Box::new(substitute(x, t1, left)),
                Box::new(substitute(x, t1, right)),
            )
        }

        Term::Abstraction(param, body) => {
            if param == x {
                t2.clone()
            } else {
                let fv_t1 = fv(t1);

                if fv_t1.contains(param) {
                    let mut used_vars = fv(body);
                    used_vars.extend(fv_t1);
                    used_vars.insert(x.to_string());
                    used_vars.insert(param.clone());

                    let fresh = utils::fresh_var(&used_vars);

                    let renamed_body = substitute(
                        param,
                        &Term::Variable(fresh.clone()),
                        body,
                    );

                    Term::Abstraction(
                        fresh,
                        Box::new(substitute(x, t1, &renamed_body)),
                    )
                } else {
                    Term::Abstraction(
                        param.clone(),
                        Box::new(substitute(x, t1, body)),
                    )
                }
            }
        }
    }
}

/// Call-by-Value reducer.
/// Returns Some(reduced_term) or None if no reduction is possible.
/// Returns one reduction step according to Call-by-Value semantics.
pub fn reduce_cbv(t: &Term) -> Option<Term> {
    match t {
        // Variables cannot be reduced.
        Term::Variable(_) => None,

        // Lambda abstractions are values, so they cannot be reduced.
        Term::Abstraction(_, _) => None,

        // Only applications may be reducible.
        Term::Application(left, right) => {

            // First, try to reduce the left side.
            // CBV always reduces the function before the argument.
            if let Some(new_left) = reduce_cbv(left) {
                return Some(Term::Application(
                    Box::new(new_left),
                    right.clone(),
                ));
            }

            // If the left side is a lambda abstraction,
            // we may eventually perform beta-reduction.
            if let Term::Abstraction(param, body) = &**left {

                // Before beta-reduction, reduce the argument.
                if let Some(new_right) = reduce_cbv(right) {
                    return Some(Term::Application(
                        left.clone(),
                        Box::new(new_right),
                    ));
                }

                // In CBV, beta-reduction is allowed only when
                // the argument is already a value.
                if let Term::Abstraction(_, _) = &**right {
                    return Some(substitute(param, right, body));
                }
            }

            // No reduction rule applies.
            None
        }
    }
}

/// Call-by-Name reducer.
/// Returns Some(reduced_term) or None if no reduction is possible.
pub fn reduce_cbn(t: &Term) -> Option<Term> {
    match t {
        // Variables cannot be reduced.
        Term::Variable(_) => None,

        // Lambda abstractions are already in normal form.
        Term::Abstraction(_, _) => None,

        Term::Application(left, right) => {

            // If the left side is a lambda,
            // perform beta-reduction immediately.
            if let Term::Abstraction(param, body) = &**left {
                return Some(substitute(param, right, body));
            }

            // Otherwise, try to reduce the left side.
            if let Some(new_left) = reduce_cbn(left) {
                return Some(Term::Application(
                    Box::new(new_left),
                    right.clone(),
                ));
            }

            None
        }
    }
}