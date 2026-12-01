use super::Solve;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};

#[derive(Default)]
pub struct Solution {
    containers: Vec<(i32, i32)>,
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
        let f = std::fs::File::open("./inputs/day1.txt").unwrap();
        let f = BufReader::new(f);
        let mut counts = HashMap::new();
        for line in f.split(b'\n') {
            let line = line.unwrap();
            let value = std::str::from_utf8(&line).unwrap().parse::<i32>().unwrap();
            counts.entry(value).and_modify(|v| *v += 1).or_insert(1);
        }

        let mut containers: Vec<(i32, i32)> = Vec::with_capacity(counts.len());
        containers.extend(counts.into_iter());
        containers.sort_by(|a, b| b.1.cmp(&a.1));
        self.containers = containers;
    }

    fn part1(&mut self) {
        let total = self.containers[0].0 * self.containers[1].0 * self.containers[2].0;
        println!("Part 1: {total}");
    }

    fn part2(&mut self) {
        self.containers.sort_by(|a, b| a.1.cmp(&b.1));
        let total = self.containers[0].0 * self.containers[1].0 * self.containers[2].0;

        println!("Part 2: {total}");
    }
}
