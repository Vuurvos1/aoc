use crate::Solution;
use std::fmt::Display;

pub struct Day11;

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl Solution for Day11 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let instructions = parse(input);

        let mut acc = 2026;
        for inst in instructions {
            let go = match inst.cond {
                None => true,
                Some(Cond::Gt(n)) => acc > n,
                Some(Cond::Lt(n)) => acc < n,
            };
            if !go {
                continue;
            }
            match inst.op {
                Op::Add(n) => acc += n,
                Op::Sub(n) => acc = n - acc,
            };
        }

        acc
    }

    fn solve_p2(&self, _input: &str) -> impl Display {
        0
    }
}

fn parse(input: &str) -> Vec<Instr> {
    input
        .lines()
        .map(|line| {
            let rest = line.strip_prefix("acc = ").unwrap();
            let (expr, cond) = match rest.split_once(" if acc ") {
                Some((e, c)) => (e, Some(c)),
                None => (rest, None),
            };

            let mut t = expr.split_whitespace();
            let op = match (t.next().unwrap(), t.next().unwrap(), t.next().unwrap()) {
                ("acc", "+", n) => Op::Add(n.parse().unwrap()),
                (n, "-", "acc") => Op::Sub(n.parse().unwrap()),
                _ => unreachable!(),
            };

            let cond = cond.map(|c| {
                let (cmp, n) = c.split_once(' ').unwrap();
                let n = n.parse().unwrap();
                match cmp {
                    "<" => Cond::Lt(n),
                    ">" => Cond::Gt(n),
                    _ => unreachable!(),
                }
            });

            Instr { op, cond }
        })
        .collect()
}
