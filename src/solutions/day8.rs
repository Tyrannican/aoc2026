use super::Solve;
use std::io::{BufRead, BufReader};

#[derive(Default)]
pub struct Solution {
    seed: String,
    pwd_start: usize,
    pwd_length: usize,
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
        let f = std::fs::File::open("./inputs/day8.txt").expect("a valid file");
        let f = BufReader::new(f);

        let mut codes = Vec::with_capacity(3);
        for line in f.lines() {
            let line = line.unwrap();
            let (_, v) = line.split_once(": ").unwrap();
            codes.push(v.to_string());
        }

        self.seed = codes[0].to_string();
        self.pwd_start = codes[1].parse().unwrap();
        self.pwd_length = codes[2].parse().unwrap();
    }

    fn part1(&mut self) {
        let mut output = self.seed.as_bytes().to_vec();
        let mut left = 0;
        let mut right = 1;

        loop {
            if output.len() >= (self.pwd_start + self.pwd_length) {
                break;
            }
            let s: Vec<_> = output[left..right].into_iter().copied().rev().collect();
            output.extend(s);
            left += 1;
            right += 2;
        }

        let result = std::str::from_utf8(
            &output[self.pwd_start - 1..(self.pwd_start + self.pwd_length) - 1],
        )
        .unwrap();

        println!("Part 1: {result}");
    }

    fn part2(&mut self) {}
}
