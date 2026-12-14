use crate::Solution;
use std::{collections::HashMap, fmt::Display};
use z3::{ast::Real, SatResult, Solver};

pub struct Day07;

#[derive(Debug, Clone)]
enum Instruction<'a> {
    Point {
        name: &'a str,
        x: i32,
        y: i32,
    },
    Distance {
        name: &'a str,
        dx: i32,
        dy: i32,
        from: &'a str,
    },
    Between {
        name: &'a str,
        a: &'a str,
        b: &'a str,
    },
}

impl Solution for Day07 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let mut instructions = parse(input);

        let mut points: HashMap<&str, (i32, i32)> = HashMap::new();

        while !instructions.is_empty() {
            let before = instructions.len();
            instructions.retain(|ins| match *ins {
                Instruction::Point { name, x, y } => {
                    points.insert(name, (x, y));
                    false
                }
                Instruction::Distance { name, dx, dy, from } => match points.get(from) {
                    Some((x, y)) => {
                        points.insert(name, (x + dx, y + dy));
                        false
                    }
                    None => true,
                },
                Instruction::Between { name, a, b } => {
                    match (points.get(a).copied(), points.get(b).copied()) {
                        (Some((ax, ay)), Some((bx, by))) => {
                            points.insert(name, (mid(ax, bx), mid(ay, by)));
                            false
                        }
                        _ => true,
                    }
                }
            });

            if instructions.len() == before {
                println!("no progress");
                break;
            }
        }

        let shovel = points.get("SHOVEL").unwrap();
        format!("{},{}", shovel.0, shovel.1)
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let instructions = parse(input);

        let solver = Solver::new();

        let mut vars: HashMap<String, Real> = HashMap::new();
        let mut var = |name: &str, axis: &str| -> Real {
            let key = format!("{name}_{axis}"); // e.g. "B_x"
            vars.entry(key.clone())
                .or_insert_with(|| Real::new_const(key)) // new unknown, once
                .clone()
        };

        for instruction in instructions {
            match instruction {
                Instruction::Point { name, x, y } => {
                    solver.assert(var(name, "x").eq(num(x as i64)));
                    solver.assert(var(name, "y").eq(num(y as i64)));
                }
                Instruction::Distance { name, dx, dy, from } => {
                    solver.assert((var(name, "x") - var(from, "x")).eq(num(dx as i64)));
                    solver.assert((var(name, "y") - var(from, "y")).eq(num(dy as i64)));
                }
                Instruction::Between { name, a, b } => {
                    solver.assert((var(name, "x") * num(2)).eq(var(a, "x") + var(b, "x")));
                    solver.assert((var(name, "y") * num(2)).eq(var(a, "y") + var(b, "y")));
                }
            }
        }

        assert_eq!(
            solver.check(),
            SatResult::Sat,
            "instructions contradict each other"
        );
        let model = solver.get_model().unwrap();
        let mut coord = |axis: &str| {
            let (n, d) = model
                .eval(&var("X", axis), true)
                .unwrap()
                .as_rational()
                .unwrap();
            assert_eq!(d, 1, "X_{axis} = {n}/{d} is not a whole number");
            n
        };
        format!("{},{}", coord("x"), coord("y"))
    }
}

fn parse(input: &str) -> Vec<Instruction<'_>> {
    input
        .lines()
        .map(|line| {
            let l: Vec<&str> = line.split_whitespace().collect();
            match l[2] {
                "at" => {
                    let (x, y) = l[3].split_once(',').unwrap();
                    Instruction::Point {
                        name: l[0],
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    }
                }
                "between" => Instruction::Between {
                    name: l[0],
                    a: l[3],
                    b: l[5],
                },
                _ => {
                    let (dx, dy) = l[2].split_once(',').unwrap();
                    Instruction::Distance {
                        name: l[0],
                        dx: dx.parse().unwrap(),
                        dy: dy.parse().unwrap(),
                        from: l[4],
                    }
                }
            }
        })
        .collect()
}

fn num(n: i64) -> Real {
    Real::from_rational(n, 1)
}

fn mid(a: i32, b: i32) -> i32 {
    a + (b - a) / 2
}
