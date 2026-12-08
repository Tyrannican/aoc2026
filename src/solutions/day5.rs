use itertools::{Itertools, repeat_n};

use super::Solve;
use std::{
    collections::HashSet,
    io::{BufRead, BufReader},
};

#[derive(Default)]
pub struct Solution {
    operations: Vec<Operation>,
}

impl Solution {
    pub fn new() -> Self {
        let mut s = Self::default();
        s.parse_input();
        s
    }
}

impl Solve for Solution {
    fn parse_input(&mut self) {
        let f = std::fs::File::open("./inputs/day5.txt").expect("a valid file");
        let f = BufReader::new(f);
        let mut ops = Vec::new();
        for entry in f.split(b' ') {
            let entry = entry.unwrap();
            let trimmed = entry.trim_ascii();
            match &trimmed[1..trimmed.len() - 1] {
                b"oct" => ops.push(Operation::Octal),
                b"bksp" => ops.push(Operation::Backspace),
                other => match &other[0] {
                    ch if ch.is_ascii_digit() => {
                        if other.contains(&b'-') {
                            let pos = other.iter().position(|c| *c == b'-').unwrap();
                            let first = std::str::from_utf8(&other[..pos])
                                .unwrap()
                                .parse::<u32>()
                                .unwrap();
                            let second = std::str::from_utf8(&other[pos + 2..])
                                .unwrap()
                                .parse::<u32>()
                                .unwrap();

                            ops.push(Operation::Replace((first, second)));
                        } else {
                            let num = std::str::from_utf8(&other[..])
                                .unwrap()
                                .parse::<u32>()
                                .unwrap();
                            ops.push(Operation::Append(num));
                        }
                    }
                    ch if *ch == b'*' || *ch == b'/' => {
                        let num = std::str::from_utf8(&other[1..])
                            .unwrap()
                            .parse::<u32>()
                            .unwrap();
                        if *ch == b'*' {
                            ops.push(Operation::Multiply(num));
                        } else {
                            ops.push(Operation::Divide(num));
                        }
                    }
                    invalid => panic!("invalid char: {}", *invalid as char),
                },
            }
        }

        self.operations = ops;
    }

    fn part1(&mut self) {
        let mut uniq: HashSet<u32> = HashSet::new();
        for n in 1..4 {
            for ops in repeat_n(self.operations.iter(), n).multi_cartesian_product() {
                let input = ops.iter().fold(0, |acc, &op| op.apply(acc));
                uniq.insert(input);
            }
        }

        println!("Part 1: {}", uniq.iter().sum::<u32>());
    }

    fn part2(&mut self) {
        let start = 0;
        let mut seen = [false; 10_000];
        let mut stack = vec![start];
        seen[start] = true;

        while let Some(value) = stack.pop() {
            for op in self.operations.iter() {
                let next = op.apply(value as u32);
                if !seen[next as usize] {
                    seen[next as usize] = true;
                    stack.push(next as usize);
                }
            }
        }

        let total = (0..10_000)
            .filter(|v| seen[*v])
            .map(|v| v as u32)
            .sum::<u32>();

        println!("Total: {total}");
    }
}

#[derive(Debug, Hash, PartialEq, Eq)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace((u32, u32)),
    Octal,
    Backspace,
}

impl Operation {
    #[inline]
    fn apply(&self, input: u32) -> u32 {
        let output = match self {
            Self::Append(app) => (input * 10) + app,
            Self::Multiply(mul) => input * mul,
            Self::Divide(div) => input / div,
            Self::Replace((from, to)) => {
                if input == 0 {
                    return if *from == 0 { *to } else { 0 };
                }

                let diff = *to as i64 - *from as i64;
                let mut out = input as i64;
                let mut rest = input;
                let mut idx: i64 = 1;

                while rest > 0 {
                    if rest % 10 == *from {
                        out += diff * idx;
                    }

                    rest /= 10;
                    idx *= 10;
                }

                out as u32
            }
            Self::Octal => format!("{:o}", input).parse::<u32>().unwrap(),
            Self::Backspace => input / 10,
        };

        if output > 9999 { input } else { output }
    }
}
