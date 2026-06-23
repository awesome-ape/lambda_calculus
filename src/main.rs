// Declare modules
mod utils;
mod lexer;
mod parser;
mod reducer;

use parser::{Term, parse};
use reducer::{reduce_cbv, reduce_cbn};

/// Recursive evaluation helper.
/// Runs the reducer until None is returned.
fn evaluate(reduce_func: fn(&Term) -> Option<Term>, t: Term) {
    print!("{}", t);
    match reduce_func(&t) {
        None => {
            println!(" =/=>\n");
        }
        Some(t_prime) => {
            print!(" ==>\n\n");
            evaluate(reduce_func, t_prime);
        }
    }
}

fn main() {
    let s1 = "
    let tru = (\\t.(\\f.t)) in
    let fls = (\\t.(\\f.f)) in
    let and = (\\b.(\\c. ((b c) fls))) in
    ((and tru) tru)
    ";

    let s2 = "
    let tru = (\\t.(\\f.t)) in
    let fls = (\\t.(\\f.f)) in
    let and = (\\b.(\\c. ((b c) fls))) in
    ((and fls) tru)
    ";

    let s3 = "((\\id1.(t1 id1)) (\\id2.(t1 t2)))";

    let _s4 = "(((\\id1.(t1 id1)) (\\id2.(t1 t2))) ((\\id1.(t1 id1)) (\\id2.(t1 t2))))";

    let s5 = "((\\id1.(t1 id1)) (\\id1.(t1)))";

    let s6 = "
    let tru = (\\t.(\\f.t)) in
    let fls = (\\t.(\\f.f)) in
    let and = (\\b.(\\c. ((b c) fls))) in
    let not = (\\x.((x fls) tru)) in
    (((not and) fls) tru)
    ";

    println!("\nEvaluating:\n{}\nin cbn semantics:\n", s1);
    evaluate(reduce_cbn, parse(s1));

    println!("\n\nEvaluating:\n{}\nin cbv semantics:\n", s2);
    evaluate(reduce_cbv, parse(s2));

    println!("\n\n Testing on:\n{}\nReduce cbv\n", s3);
    evaluate(reduce_cbv, parse(s3));

    println!("\n\n Testing on:\n{}\nReduce cbn\n", s3);
    evaluate(reduce_cbn, parse(s3));

    // Note: s4 results in a loop or stack overflow.
    // println!("\n\n Testing on:\n{}\nReduce cbv\n", _s4);
    // evaluate(reduce_cbv, parse(_s4));

    println!("\n\n Testing on:\n{}\nReduce cbv\n", s5);
    evaluate(reduce_cbv, parse(s5));

    println!("\n\n Testing on:\n{}\nReduce cbv\n", s6);
    evaluate(reduce_cbv, parse(s6));

    println!("\n\n Testing on:\n{}\nReduce cbn\n", s6);
    evaluate(reduce_cbn, parse(s6));

    // Q1.1: (λz.z)(λy.yy)(λx.xa) - left-associative application
    let q1_1 = "(((\\ z.z) (\\ y.(y y))) (\\ x.(x a)))";
    println!("\n\n Testing Q1.1:\n{}\nReduce cbv\n", q1_1);
    evaluate(reduce_cbv, parse(q1_1));

    // Q2.1: test (or tru fls) a b - should reduce to a (or tru fls = tru)
    let q2_1 = "
    let tru = (\\t.(\\f.t)) in
    let fls = (\\t.(\\f.f)) in
    let or = (\\b.(\\c.((b tru) c))) in
    ((((\\l.(\\m.(\\n.((l m) n)))) ((or tru) fls)) (\\x.x)) (\\y.y))
    ";
    println!("\n\n Testing Q2.1 - test (or tru fls) a b:\n{}\nReduce cbv\n", q2_1);
    evaluate(reduce_cbv, parse(q2_1));

    // Q3.1: succ c0 - should reduce to c1 = λs.λz.(s z)
    let q3_1 = "
    let c0 = (\\s.(\\z.z)) in
    let succ = (\\n.(\\s.(\\z.(s ((n s) z))))) in
    (succ c0)
    ";
    println!("\n\n Testing Q3.1 - succ c0:\n{}\nReduce cbn\n", q3_1);
    evaluate(reduce_cbn, parse(q3_1));
}