use z3::ast::Int;
use z3::Solver;

fn main() {
    // define Int values representing the number of apples each friend has
    let alice = Int::fresh_const("alice");
    let bob = Int::fresh_const("bob");
    let charlie = Int::fresh_const("charlie");
    // instantiate a Solver
    let solver = Solver::new();
    // encode the constraints of the problem as Bool-valued Asts
    // and assert them in the solver
    solver.assert((&alice + &bob + &charlie).eq(30));
    solver.assert(alice.ge(0));
    solver.assert(bob.ge(0));
    solver.assert(charlie.ge(0));
    solver.assert(alice.ge(5));
    solver.assert((&bob % 2).eq(0));
    solver.assert(charlie.ge(&bob));
    solver.assert(alice.eq(&charlie * 3));
    // iterate over the solutions to our variables
    for solution in solver
        .solutions([alice, bob, charlie], false)
        // we use take to ensure that this loop terminates in case there are very many solutions
        .take(100) {
        // extract concrete values for each modeled Int Ast
        let solution: Vec<u64> = solution.iter().map(Int::as_u64).map(Option::unwrap).collect();
        let alice = solution[0];
        let bob = solution[1];
        let charlie = solution[2];
        println!("alice: {alice}, bob: {bob}, charlie: {charlie}");
        // check that the concrete values match the constraints we gave the solver
        assert_eq!(alice + bob + charlie, 30);
        assert!(alice >= 5);
        assert_eq!(bob % 2, 0);
        assert!(charlie >= bob);
        assert_eq!(alice, charlie * 3);
    }}
