pub mod sudoku {
    use std::borrow::Borrow;
    use std::{fs, io};
    use z3::SatResult::Unsat;
    use z3::Solver;
    use z3::ast::{Ast, Bool, Int};

    pub struct Sudoku {
        solver: Solver,
        values: Vec<Vec<i32>>,
        cells: Vec<Vec<Int>>,
    }

    impl Sudoku {
        pub fn load_from_file(filename: &str) -> io::Result<Sudoku> {
            let contents = fs::read_to_string(filename)?;
            let s = to_sudoku(&contents);
            Ok(Self::new(s.clone()))
        }

        pub fn new(values: Vec<Vec<i32>>) -> Self {
            let mut solver = Solver::new();
            let cells = Self::generate_cells_and_constraints(&mut solver);
            let mut solver = Sudoku {
                solver,
                cells,
                values,
            };
            solver.add_value_constraints();
            solver
        }

        fn assert<T: Borrow<Bool>>(&self, ast: T) {
            self.solver.assert(ast)
        }

        /// Creates the variables for the matrix, and adds the sudoku constraints.
        /// Returns the matrix of variables.
        fn generate_cells_and_constraints(solver: &mut Solver) -> Vec<Vec<Int>> {
            let mut cells = vec![];
            // 9x9 matrix of integer variables
            for i in 0..9 {
                let mut row = vec![];
                for j in 0..9 {
                    row.push(Int::new_const(format!("x_{i}_{j}")));
                    solver.assert(row[j].ge(1) & row[j].le(9));
                }
                cells.push(row);
            }
            // rows are distinct
            for i in 0..9 {
                solver.assert(Int::distinct(&cells[i].iter().collect::<Vec<&Int>>()));
            }
            // columns are distinct
            for j in 0..9 {
                let column: Vec<&Int> = (0..9).map(|i| &cells[i][j]).collect();
                solver.assert(Int::distinct(&column));
            }
            // 3x3 block constraints
            for block_i in 0..3 {
                for block_j in 0..3 {
                    let mut block = vec![];
                    for i in 0..3 {
                        for j in 0..3 {
                            block.push(&cells[block_i * 3 + i][block_j * 3 + j]);
                        }
                    }
                    solver.assert(Int::distinct(&block));
                }
            }

            cells
        }

        /// Adds the constraints for the specific sudoku values
        fn add_value_constraints(&mut self) {
            for i in 0..9 {
                for j in 0..9 {
                    if self.values[i][j] != 0 {
                        self.assert(&self.cells[i][j].eq(&Int::from_i64(self.values[i][j] as i64)));
                    }
                }
            }
        }

        pub(crate) fn print(&self) {
            print_matrix(&self.values)
        }
        /// prints all the sudoku solutions
        pub(crate) fn print_solutions(&mut self) {
            let result = self.solver.check();
            println!("{:?}", self.solver.get_statistics());

            println!("Solutions? {:?}", result);
            if result == Unsat {
                println!("No solutions");
                println!("{:?}", self.solver.get_proof());
            } else {
                println!(
                    "Solutions: {:?}",
                    self.solver.solutions(self.cells.clone(), false).count()
                );
            };
            for (i, solution) in self.solver.solutions(self.cells.clone(), false).enumerate() {
                println!("Solution {}:", i);
                print_matrix(
                    &solution
                        .iter()
                        .map(|cell| {
                            cell.iter()
                                .map(|cell| cell.as_i64().unwrap() as i32)
                                .collect()
                        })
                        .collect(),
                )
            }
        }
    }

    fn print_matrix(matrix: &Vec<Vec<i32>>) {
        println!("┌───────────────────────┐");
        for (i, row) in matrix.iter().enumerate() {
            print!("│ ");
            for (j, &val) in row.iter().enumerate() {
                if val == 0 {
                    print!("· ");
                } else {
                    print!("{} ", val);
                }
                if (j + 1) % 3 == 0 && j < 8 {
                    print!("│ ");
                }
            }
            println!("│");
            if (i + 1) % 3 == 0 && i < 8 {
                println!("├───────────────────────┤");
            }
        }
        println!("└───────────────────────┘");
    }

    /// converts a sudoku string to a matrix of integers
    fn to_sudoku(sudoku: &str) -> Vec<Vec<i32>> {
        let mut matrix = vec![vec![0; 9]; 9];
        let mut row = 0;
        let mut col = 0;

        let filtered = sudoku.replace("·", ".");
        let filtered = filtered.chars().filter(|c| c.is_digit(10) || *c == '.' || *c == '\n').collect::<String>();
        dbg!(&filtered);
        let filtered = filtered.replace("\n\n", "\n").trim().to_string();

        for c in filtered.chars() {
            dbg!(c);
            match c {
                '1'..='9' => {
                    matrix[row][col] = c.to_digit(10).unwrap() as i32;
                    col += 1;
                }
                '.' => {
                    matrix[row][col] = 0;
                    col += 1;
                }
                '\n' => {
                    row += 1;
                    col = 0;
                }
                _ => {}
            }
        }
        matrix
    }
}

fn main() {
    let solver = sudoku::Sudoku::load_from_file("sudoku.txt");
    match solver {
        Err(e) => {
            eprintln!("Error reading sudoku file: {}", e);
            return;
        }
        Ok(mut solver) => {
            solver.print();
            solver.print_solutions();
        }
    }
}
