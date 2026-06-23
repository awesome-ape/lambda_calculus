use std::collections::HashSet;
use crate::parser::Term;
use crate::utils;

fn fv(t: &Term) -> HashSet<String> {
    match t {
        Term::Variable(x) => {
            let mut set = HashSet::new();
            set.insert(x.clone());
            set
        }
        Term::Abstraction(x, body) => {
            let mut set = fv(body);
            set.remove(x);
            set
        }
        Term::Application(t1, t2) => {
            let mut set = fv(t1);
            set.extend(fv(t2));
            set
        }
    }
}

fn substitute(x: &str, t1: &Term, t2: &Term) -> Term {
    match t2 {
        Term::Variable(y) => {
            if y == x { t1.clone() } else { t2.clone() }
        }
        Term::Abstraction(y, body) => {
            if y == x {
                // x is bound here, substitution stops
                t2.clone()
            } else if !fv(t1).contains(y.as_str()) {
                Term::Abstraction(y.clone(), Box::new(substitute(x, t1, body)))
            } else {
                // y in FV(t1) -> need alpha conversion to avoid capture
                let mut used = fv(t1);
                used.extend(fv(body));
                used.insert(x.to_string());
                let z = utils::fresh_var(&used);
                let renamed = substitute(y, &Term::Variable(z.clone()), body);
                Term::Abstraction(z, Box::new(substitute(x, t1, &renamed)))
            }
        }
        Term::Application(l, r) => Term::Application(
            Box::new(substitute(x, t1, l)),
            Box::new(substitute(x, t1, r)),
        ),
    }
}

pub fn reduce_cbv(t: &Term) -> Option<Term> {
    match t {
        Term::Application(t1, t2) => match t1.as_ref() {
            Term::Abstraction(x, body) => {
                // E-AppAbs: t2 must be a value (abstraction) before we can apply
                if matches!(t2.as_ref(), Term::Abstraction(..)) {
                    Some(substitute(x, t2, body))
                } else {
                    // E-App2: t1 is already a value, reduce t2
                    reduce_cbv(t2).map(|r| Term::Application(t1.clone(), Box::new(r)))
                }
            }
            // E-App1: t1 is not a value yet, reduce it first
            _ => reduce_cbv(t1).map(|r| Term::Application(Box::new(r), t2.clone())),
        },
        _ => None,
    }
}

pub fn reduce_cbn(t: &Term) -> Option<Term> {
    match t {
        Term::Application(t1, t2) => match t1.as_ref() {
            // E-AppAbs: apply immediately, no value requirement on t2
            Term::Abstraction(x, body) => Some(substitute(x, t2, body)),
            // E-App1: reduce t1 (no E-App2 or E-Abs in CBN)
            _ => reduce_cbn(t1).map(|r| Term::Application(Box::new(r), t2.clone())),
        },
        _ => None,
    }
}
