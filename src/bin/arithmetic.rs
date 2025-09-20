use z3::Solver;
use z3::ast::{Bool, Int};

fn main() {
    let q = Int::fresh_const("quarters");
    let n = Int::fresh_const("nickles");
    let d = Int::fresh_const("dimes");
    let p = Int::fresh_const("pennies");
    let solver = Solver::new();
    let total = &q * 25 + &n * 5 + &d*10 + &p;

    let problem = total.eq(100);
    solver.assert(q.ge(0) & n.ge(0) & d.ge(0) & p.ge(0));
    solver.assert(problem);
    for solution in solver.solutions([q, d, n, p], false).take(100) {
        println!("{:?}", solution);
    }
}
