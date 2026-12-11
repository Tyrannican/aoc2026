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
        let pwd: String = (self.pwd_start - 1..self.pwd_start - 1 + self.pwd_length)
            .map(|p| get_byte(self.seed.as_bytes(), p as u64) as char)
            .collect();
        println!("Part 1: {pwd}");
    }

    fn part2(&mut self) {
        let start = 100000000000000 + self.pwd_start;
        let end = start + self.pwd_length;
        let pwd: String = (start - 1..end - 1)
            .map(|p| get_byte(self.seed.as_bytes(), p as u64) as char)
            .collect();
        println!("Part 2: {pwd}");
    }
}

#[inline]
fn get_byte(seed: &[u8], mut p: u64) -> u8 {
    let n = seed.len() as u64;
    while p >= n {
        let block = ((8 * (p - n) + 1).isqrt() - 1) / 2;
        let offset = p - (n + block * (block + 1) / 2);
        p = 2 * block - offset;
    }

    seed[p as usize]
}
