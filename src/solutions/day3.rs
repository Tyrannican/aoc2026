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

    #[inline]
    fn can_form_square(&self, pt1: Point, pt2: Point) -> bool {
        let Some((pt3, pt4)) = pt1.midpoint(&pt2) else {
            return false;
        };

        if !self.trees.contains(&pt3) || !self.trees.contains(&pt4) {
            return false;
        }

        let mut distances = Vec::with_capacity(6);
        distances.push(pt1.square_distance(&pt2));
        distances.push(pt1.square_distance(&pt3));
        distances.push(pt1.square_distance(&pt4));
        distances.push(pt2.square_distance(&pt3));
        distances.push(pt2.square_distance(&pt4));
        distances.push(pt3.square_distance(&pt4));

        distances.sort_unstable();

        let base = &distances[0];
        if *base > 0
            && distances[..4].iter().all(|d| d == base)
            && (distances[4..].iter().all(|d| *d == 2 * base))
        {
            return true;
        }

        false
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
                    self.trees.insert(Point {
                        x: x as i32,
                        y: y as i32,
                    });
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
                if cx >= self.width as i32 || cy >= self.height as i32 {
                    break;
                }

                let pt = Point::new(cx, cy);
                if !self.trees.contains(&pt) {
                    continue;
                }

                let dx = Point::new(tree.x, cy);
                let dy = Point::new(cx, tree.y);

                if self.trees.contains(&dx) && self.trees.contains(&dy) {
                    squares += 1;
                }
            }
        }

        println!("Part 1: {squares}");
    }

    fn part2(&mut self) {
        let mut squares = 0;
        let mut pts = Vec::from_iter(self.trees.iter().map(|p| *p));
        pts.sort_unstable();
        for (idx, pt1) in pts.iter().enumerate() {
            for pt2 in &pts[idx + 1..] {
                if self.can_form_square(*pt1, *pt2) {
                    squares += 1;
                }
            }
        }

        println!("Part 2: {}", squares / 2);
    }
}

#[derive(Copy, Clone, Hash, Eq, PartialEq, PartialOrd, Ord)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    #[inline]
    fn square_distance(&self, other: &Point) -> i32 {
        let dx = (self.x - other.x) as i32;
        let dy = (self.y - other.y) as i32;

        dx * dx + dy * dy
    }

    #[inline]
    fn midpoint(&self, other: &Point) -> Option<(Point, Point)> {
        let (sum_x, sum_y) = (self.x + other.x, self.y + other.y);
        let (dif_x, dif_y) = (self.x - other.x, self.y - other.y);

        let c = (sum_x - dif_y, sum_y + dif_x);
        let d = (sum_x + dif_y, sum_y - dif_x);

        if c.0 % 2 != 0 || c.1 % 2 != 0 {
            return None;
        }

        Some((Point::new(c.0 / 2, c.1 / 2), Point::new(d.0 / 2, d.1 / 2)))
    }
}

impl std::fmt::Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
