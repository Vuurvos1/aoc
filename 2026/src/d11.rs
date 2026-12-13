use crate::Solution;
use std::{collections::BTreeMap, fmt::Display};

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

const INF: i128 = 1 << 100;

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

    fn solve_p2(&self, input: &str) -> impl Display {
        let instructions = parse(input);
        let big = INF * 4;
        let mut segs: Vec<(i128, i128, i128)> = vec![(-INF, INF, 1)];

        for inst in &instructions {
            let mut moved = Vec::new();
            let mut kept = Vec::new();

            for &(a, b, m) in &segs {
                // the part of [a, b] where the guard holds (op runs)
                let (ta, tb) = match inst.cond {
                    None => (-big, big),
                    Some(Cond::Gt(t)) => (t as i128 + 1, big),
                    Some(Cond::Lt(t)) => (-big, t as i128 - 1),
                };
                let (ia, ib) = (a.max(ta), b.min(tb));
                if ia <= ib {
                    moved.push(match inst.op {
                        Op::Add(n) => (ia + n as i128, ib + n as i128, m),
                        Op::Sub(n) => (n as i128 - ib, n as i128 - ia, m),
                    });
                }
                // the parts where it doesn't (left and right of the guarded range)
                if a <= b.min(ta - 1) {
                    kept.push((a, b.min(ta - 1), m));
                }
                if a.max(tb + 1) <= b {
                    kept.push((a.max(tb + 1), b, m));
                }
            }

            // sweep: sum multiplicities over overlaps
            let mut ev: BTreeMap<i128, i128> = BTreeMap::new();
            for &(a, b, m) in kept.iter().chain(&moved) {
                *ev.entry(a).or_default() += m;
                *ev.entry(b + 1).or_default() -= m;
            }
            segs.clear();
            let (mut cur, mut it) = (0, ev.iter().peekable());
            while let (Some((&k, &d)), Some(&(&next, _))) = (it.next(), it.peek()) {
                cur += d;
                // if cur != 0 {
                //     segs.push((k, next - 1, cur));
                // }
                if cur != 0 {
                    match segs.last_mut() {
                        Some(last) if last.1 + 1 == k && last.2 == cur => last.1 = next - 1,
                        _ => segs.push((k, next - 1, cur)),
                    }
                }
            }
        }

        // layer.len()
        segs.iter()
            .find(|&&(a, b, _)| a <= 2026 && 2026 <= b)
            .map_or(0, |s| s.2)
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
