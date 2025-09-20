use z3::ast::Bool;
use z3::Solver;

fn main() {
    let x = Bool::fresh_const("x");
    let y = Bool::fresh_const("y");
    let solver = Solver::new();
    let x_and_y = &x & &y;
    let not_x_or_not_y = (!&x | !&y);
    let proposition = x_and_y.eq(!not_x_or_not_y);
    solver.assert(!proposition);
    let solution = solver.check();
    // returns Unsat. Since we asserted !proposition, that means that proposition is true!!
    println!("{:?}", solution);
}