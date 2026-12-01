use super::Solve;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub struct Solution {
    containers: Vec<i32>,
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
        let content = std::fs::read_to_string("./inputs/day1.txt").expect("it's fine");
        self.containers = content
            .split('\n')
            .filter_map(|v| v.parse::<i32>().ok())
            .collect();
    }

    fn part1(&mut self) {
        let mut counts = BTreeMap::new();
        self.containers.iter().for_each(|&count| {
            counts.entry(count).and_modify(|e| *e += 1).or_insert(1);
        });

        let mut counts = Vec::from_iter(counts);
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        let total = counts[0].0 * counts[1].0 * counts[2].0;

        println!("Part 1: {total}");
    }

    fn part2(&mut self) {}
}
