use super::Solve;
use std::io::{BufRead, BufReader};

#[derive(Default)]
pub struct Solution;

impl Solution {
    pub fn new() -> Self {
        let mut s = Self::default();
        s.parse_input();
        s
    }
}

impl Solve for Solution {
    fn parse_input(&mut self) {}

    fn part1(&mut self) {}

    fn part2(&mut self) {}
}
