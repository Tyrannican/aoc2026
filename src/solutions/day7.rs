use super::Solve;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
};

const TARGET: &str = "SHOVEL";

#[derive(Default)]
pub struct Solution {
    map: HashMap<String, Vec<Operation>>,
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

        let mut map: HashMap<String, Vec<Operation>> = HashMap::new();
        for line in f.lines() {
            let line = line.unwrap();
            let (code, op) = if line.contains("is at") {
                let (code, coords) = line.split_once(" is at ").unwrap();
                let coord = coords
                    .split_once(",")
                    .and_then(|(x, y)| Some((x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())))
                    .map(|(x, y)| Point::new(x, y))
                    .unwrap();

                (code, Operation::Pin(coord))
            } else if line.contains("is between") {
                let (code, rest) = line.split_once(" is between ").unwrap();
                let (pt1, pt2) = rest.split_once(" and ").unwrap();
                (code, Operation::Between((pt1.to_string(), pt2.to_string())))
            } else if line.contains(" is ") {
                let (code, rest) = line.split_once(" is ").unwrap();
                let (coords, pt1) = rest.split_once(" from ").unwrap();
                let pt = coords
                    .split_once(",")
                    .and_then(|(x, y)| Some((x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())))
                    .map(|(x, y)| Point::new(x, y))
                    .unwrap();

                (code, Operation::Distance((pt1.to_string(), pt)))
            } else {
                continue;
            };

            map.entry(code.to_string()).or_default().push(op);
        }

        self.map = map;
    }

    fn part1(&mut self) {
        let pins = traverse(&self.map);
        let pt = pins.get(TARGET).expect("a valid point for TARGET");
        println!("Part 1: {pt}");
    }

    fn part2(&mut self) {
        let mut pins = traverse(&self.map);
        solve_remaining(&self.map, &mut pins);
        let pt = pins.get("X").expect("a valid value for X");
        println!("Part 2: {pt}");
    }
}

// Improved version of Original Part 1
fn traverse(map: &HashMap<String, Vec<Operation>>) -> HashMap<String, Point> {
    let mut pins = HashMap::new();

    loop {
        let mut progressed = false;

        for (code, ops) in map {
            for op in ops {
                let curr = pins.get(code).copied();

                match op {
                    Operation::Pin(pt) => progressed |= pin(&mut pins, code, *pt),
                    Operation::Distance((other, pt)) => match (curr, pins.get(other).copied()) {
                        (None, Some(o)) => progressed |= pin(&mut pins, code, o + *pt),
                        (Some(c), None) => progressed |= pin(&mut pins, other, c - *pt),
                        _ => {}
                    },
                    Operation::Between((a, b)) => {
                        match (curr, pins.get(a).copied(), pins.get(b).copied()) {
                            (None, Some(pt1), Some(pt2)) => {
                                let mid = Point::new((pt1.x + pt2.x) / 2, (pt1.y + pt2.y) / 2);
                                progressed |= pin(&mut pins, code, mid);
                            }
                            (Some(c), None, Some(pt2)) => {
                                progressed |= pin(&mut pins, a, c * 2 - pt2)
                            }
                            (Some(c), Some(pt1), None) => {
                                progressed |= pin(&mut pins, b, c * 2 - pt1)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if !progressed {
            break;
        }
    }

    pins
}

fn pin(pins: &mut HashMap<String, Point>, code: &str, pt: Point) -> bool {
    if pins.contains_key(code) {
        return false;
    }

    pins.insert(code.to_string(), pt);
    true
}

// Haha, no chance
// LLM go brrrrrrrr
fn solve_remaining(map: &HashMap<String, Vec<Operation>>, pins: &mut HashMap<String, Point>) {
    const EPS: f64 = 1e-9;

    // Give each unresolved code a column index. Sort them so runs are
    // deterministic, because HashMap iteration order isn't.
    let mut unknown: Vec<&str> = Vec::new();
    for (code, ops) in map {
        unknown.push(code);
        for op in ops {
            match op {
                Operation::Pin(_) => {}
                Operation::Distance((o, _)) => unknown.push(o),
                Operation::Between((a, b)) => unknown.extend([a.as_str(), b.as_str()]),
            }
        }
    }
    unknown.retain(|c| !pins.contains_key(*c));
    unknown.sort();
    unknown.dedup();
    if unknown.is_empty() {
        return;
    }

    let n = unknown.len();
    let col: HashMap<&str, usize> = unknown.iter().enumerate().map(|(i, c)| (*c, i)).collect();

    // Build one row per Operation. Columns 0..n hold coefficients, and columns
    // n and n+1 hold the x and y right-hand sides. A known code contributes to
    // the RHS instead of a column.
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (code, ops) in map {
        for op in ops {
            let mut r = vec![0.0; n + 2];
            let term = |r: &mut Vec<f64>, name: &str, coef: f64| match pins.get(name) {
                Some(p) => {
                    r[n] -= coef * p.x as f64;
                    r[n + 1] -= coef * p.y as f64;
                }
                None => r[col[name]] += coef,
            };

            match op {
                Operation::Pin(p) => {
                    term(&mut r, code, 1.0);
                    r[n] += p.x as f64;
                    r[n + 1] += p.y as f64;
                }
                Operation::Distance((o, d)) => {
                    term(&mut r, code, 1.0);
                    term(&mut r, o, -1.0);
                    r[n] += d.x as f64;
                    r[n + 1] += d.y as f64;
                }
                Operation::Between((a, b)) => {
                    term(&mut r, code, 2.0);
                    term(&mut r, a, -1.0);
                    term(&mut r, b, -1.0);
                }
            }

            // Rows whose codes are all known add nothing to the system.
            if r[..n].iter().any(|v| v.abs() > EPS) {
                rows.push(r);
            }
        }
    }

    // Gauss-Jordan elimination with partial pivoting (pick the largest
    // coefficient in each column to keep the f64 error down). After this, each
    // pivot column has a 1 in its row and 0 everywhere else.
    let mut pivot_row: Vec<Option<usize>> = vec![None; n];
    let mut r = 0;
    for c in 0..n {
        if r == rows.len() {
            break;
        }
        let best = (r..rows.len())
            .max_by(|&i, &j| rows[i][c].abs().total_cmp(&rows[j][c].abs()))
            .unwrap();
        if rows[best][c].abs() < EPS {
            continue; // free column: nothing pins this code down (yet)
        }
        rows.swap(r, best);

        let piv = rows[r][c];
        rows[r].iter_mut().for_each(|v| *v /= piv);
        let pivot = rows[r].clone();

        for (i, row) in rows.iter_mut().enumerate() {
            let f = row[c];
            if i != r && f.abs() > EPS {
                row.iter_mut().zip(&pivot).for_each(|(v, p)| *v -= f * p);
            }
        }

        pivot_row[c] = Some(r);
        r += 1;
    }

    // An all-zero row with a nonzero RHS means 0 = k: two facts disagree.
    for row in &rows[r..] {
        if row[n].abs() > EPS || row[n + 1].abs() > EPS {
            eprintln!("warning: input has contradictory constraints");
            break;
        }
    }

    // A code is solved only if its pivot row has no free columns left;
    // otherwise its value depends on a code nobody pinned.
    for (c, name) in unknown.iter().enumerate() {
        let Some(p) = pivot_row[c] else { continue };
        let row = &rows[p];
        let determined = (0..n).all(|k| k == c || row[k].abs() < EPS);
        if determined {
            pins.insert(
                name.to_string(),
                Point::new(row[n].round() as i32, row[n + 1].round() as i32),
            );
        }
    }
}

type Travel = (String, Point);
type Pair = (String, String);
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

impl std::ops::Mul<i32> for Point {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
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
