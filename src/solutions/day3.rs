use super::Solve;
use std::{
    collections::HashSet,
    io::{BufRead, BufReader},
};

#[derive(Default)]
pub struct Solution {
    width: usize,
    height: usize,
    trees: HashSet<Point>,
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
        let f = std::fs::File::open("./inputs/day3.txt").expect("valid file");
        let f = BufReader::new(f);

        for (y, line) in f.split(b'\n').enumerate() {
            let line = line.unwrap();
            self.height += 1;
            self.width = line.len();
            for (x, ch) in line.iter().copied().enumerate() {
                if ch == b'#' {
                    self.trees.insert(Point { x, y });
                }
            }
        }
    }

    fn part1(&mut self) {
        let mut squares = 0;
        for tree in self.trees.iter() {
            let mut cx = tree.x;
            let mut cy = tree.y;

            loop {
                cx += 1;
                cy += 1;
                if cx >= self.width || cy >= self.height {
                    break;
                }

                let pt = Point { x: cx, y: cy };
                if !self.trees.contains(&pt) {
                    continue;
                }

                let dx = Point { x: tree.x, y: cy };
                let dy = Point { x: cx, y: tree.y };

                if self.trees.contains(&dx) && self.trees.contains(&dy) {
                    squares += 1;
                }
            }
        }

        println!("Part 1: {squares}");
    }

    fn part2(&mut self) {}
}

#[derive(Copy, Clone, Hash, Eq, PartialEq, PartialOrd, Ord)]
struct Point {
    x: usize,
    y: usize,
}

impl std::fmt::Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
