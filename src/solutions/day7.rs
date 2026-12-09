use super::Solve;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
};

const TARGET: &str = "SHOVEL";

#[derive(Default)]
pub struct Solution {
    map: HashMap<String, Operation>,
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
        let f = std::fs::File::open("./inputs/day7.txt").expect("a valid file");
        let f = BufReader::new(f);

        let mut map = HashMap::new();
        for line in f.lines() {
            let line = line.unwrap();
            if line.contains("is at") {
                let (code, coords) = line.split_once(" is at ").unwrap();
                let coord = coords
                    .split_once(",")
                    .and_then(|(x, y)| Some((x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())))
                    .map(|(x, y)| Point::new(x, y))
                    .unwrap();

                map.insert(code.to_string(), Operation::Pin(coord));
            } else if line.contains("is between") {
                let (code, rest) = line.split_once(" is between ").unwrap();
                let (pt1, pt2) = rest.split_once(" and ").unwrap();
                map.insert(
                    code.to_string(),
                    Operation::Between((pt1.to_string(), pt2.to_string())),
                );
            } else if line.contains(" is ") {
                let (code, rest) = line.split_once(" is ").unwrap();
                let (coords, pt1) = rest.split_once(" from ").unwrap();
                let pt = coords
                    .split_once(",")
                    .and_then(|(x, y)| Some((x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())))
                    .map(|(x, y)| Point::new(x, y))
                    .unwrap();

                map.insert(code.to_string(), Operation::Distance((pt1.to_string(), pt)));
            }
        }

        self.map = map;
    }

    fn part1(&mut self) {
        traverse(TARGET, &mut self.map);
        let Operation::Pin(pt) = self.map[TARGET] else {
            panic!("error in tracing");
        };

        println!("Part 1: {pt}");
    }

    fn part2(&mut self) {}
}

type Travel = (String, Point);
type Pair = (String, String);

fn traverse(code: &str, map: &mut HashMap<String, Operation>) -> Point {
    match map[code].clone() {
        Operation::Pin(pt) => pt,
        Operation::Between((a, b)) => {
            let pt1 = traverse(&a, map);
            let pt2 = traverse(&b, map);
            let pt = Point::new((pt1.x + pt2.x) / 2, (pt1.y + pt2.y) / 2);

            if let Some(val) = map.get_mut(code) {
                *val = Operation::Pin(pt);
            }
            pt
        }
        Operation::Distance((n, pt)) => match map.get(&n).unwrap() {
            Operation::Pin(p) => {
                let new_point = pt + *p;
                if let Some(val) = map.get_mut(code) {
                    *val = Operation::Pin(new_point);
                }

                new_point
            }
            _ => {
                let p = traverse(&n, map);
                let new_point = pt + p;
                if let Some(val) = map.get_mut(code) {
                    *val = Operation::Pin(new_point);
                }

                new_point
            }
        },
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

#[derive(Debug, Clone)]
enum Operation {
    Pin(Point),
    Distance(Travel),
    Between(Pair),
}
