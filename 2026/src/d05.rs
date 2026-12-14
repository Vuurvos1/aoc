use std::fmt::Display;

use crate::Solution;

pub struct Day05;

#[derive(Clone, Copy)]
enum Instruction {
    Add(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Solution for Day05 {
    fn solve_p1(&self, input: &str) -> impl Display {
        // [A] * 10 + A
        // [*A] * A
        // [/A] / x (floor)
        // [A->B] String -> Replace -> Digit
        // [oct] replace with octal reprensentation
        // [bksp] / 10

        let instructions = parse(input);

        let mut outcomes = [false; 10000];

        // all n, n^2 and n^3 instruction combinations
        for &x in &instructions {
            let a = apply(x, 0);
            outcomes[a as usize] = true;
            for &y in &instructions {
                let b = apply(y, a);
                outcomes[b as usize] = true;
                for &z in &instructions {
                    let c = apply(z, b);
                    outcomes[c as usize] = true;
                }
            }
        }

        outcomes
            .iter()
            .enumerate()
            .filter(|(_, &hit)| hit)
            .map(|(i, _)| i)
            .sum::<usize>()
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let instructions = parse(input);

        let mut seen = [false; 10000];
        seen[0] = true;

        let mut queue = Vec::from([0u32]);

        while let Some(v) = queue.pop() {
            for &ins in &instructions {
                let next = apply(ins, v);
                if next < 10000 && !seen[next as usize] {
                    seen[next as usize] = true;
                    queue.push(next);
                }
            }
        }

        seen.iter()
            .enumerate()
            .filter(|(_, &hit)| hit)
            .map(|(i, _)| i)
            .sum::<usize>()
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .split_whitespace()
        .map(|tok| {
            let t = tok.trim_matches(|c| c == '[' || c == ']');
            match t {
                "oct" => Instruction::Oct,
                "bksp" => Instruction::Bksp,
                _ if t.starts_with('*') => Instruction::Mult(t[1..].parse().unwrap()),
                _ if t.starts_with('/') => Instruction::Div(t[1..].parse().unwrap()),
                _ if t.contains("->") => {
                    let (a, b) = t.split_once("->").unwrap();
                    Instruction::Replace(a.parse().unwrap(), b.parse().unwrap())
                }
                _ => Instruction::Add(t.parse().unwrap()),
            }
        })
        .collect()
}

fn apply(ins: Instruction, v: u32) -> u32 {
    match ins {
        Instruction::Add(a) => v * 10 + a,
        Instruction::Mult(a) => v * a,
        Instruction::Div(a) => v.checked_div(a).unwrap_or(a), // None when a == 0
        Instruction::Replace(a, b) => v
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap_or(v),
        Instruction::Oct => format!("{:o}", v).parse().unwrap_or(v),
        Instruction::Bksp => v / 10,
    }
}
