use super::Solve;
use std::io::{BufRead, BufReader};

#[derive(Default)]
pub struct Solution {
    barcodes: Vec<Barcode>,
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
        let f = std::fs::File::open("./inputs/day4.txt").expect("a valid file");
        let f = BufReader::new(f);

        self.barcodes = f
            .split(b'\n')
            .map(|line| {
                let line = line.unwrap();
                Barcode::new(line)
            })
            .collect();
    }

    fn part1(&mut self) {
        let total = self
            .barcodes
            .iter()
            .map(|b| b.minimum_instructions())
            .sum::<u32>();

        println!("Part 1: {total}");
    }

    fn part2(&mut self) {
        let combined: Vec<_> = self
            .barcodes
            .iter()
            .map(|b| b.code.clone())
            .flatten()
            .collect();

        let barcode = Barcode::new(combined);
        println!("Part 2: {}", barcode.minimum_instructions());
    }
}

struct Barcode {
    code: Vec<u8>,
}

impl Barcode {
    fn new(code: Vec<u8>) -> Self {
        Self { code }
    }

    fn minimum_instructions(&self) -> u32 {
        for p in 1..=self.code.len() {
            let mut groups: Vec<Option<u8>> = vec![None; p];
            let fits = self.code.iter().enumerate().all(|(idx, c)| {
                if *c == b'?' {
                    return true;
                }

                match groups[idx % p] {
                    Some(code) => code == *c,
                    None => {
                        groups[idx % p] = Some(*c);
                        true
                    }
                }
            });

            if fits {
                return p as u32;
            }
        }

        0
    }
}

impl std::fmt::Debug for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.code.iter().map(|c| *c as char).collect::<String>(),
        )
    }
}
