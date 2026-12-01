use super::Solve;
use std::collections::{BTreeMap, HashMap};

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
        let content = std::fs::read_to_string("./inputs/day1.txt").expect("it's fine");
        let mut counts = BTreeMap::new();
        content
            .split('\n')
            .filter_map(|v| v.parse::<i32>().ok())
            .for_each(|container| {
                counts.entry(container).and_modify(|e| *e += 1).or_insert(1);
            });

        self.containers = Vec::from_iter(counts);
    }

    fn part1(&mut self) {
        self.containers.sort_by(|a, b| b.1.cmp(&a.1));
        let total = self.containers[0].0 * self.containers[1].0 * self.containers[2].0;

        println!("Part 1: {total}");
    }

    fn part2(&mut self) {
        self.containers.sort_by(|a, b| a.1.cmp(&b.1));
        let total = self.containers[0].0 * self.containers[1].0 * self.containers[2].0;

        println!("Part 2: {total}");
    }
}
