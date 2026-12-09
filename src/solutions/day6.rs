//! I got most of the way there...

use super::Solve;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader};

#[derive(Default)]
pub struct Solution {
    map: HashMap<u32, HashSet<u32>>,
}

impl Solution {
    pub fn new() -> Self {
        let mut s = Self::default();
        s.parse_input();
        s
    }
}

impl Solution {
    fn middle_point(&self) -> u32 {
        let corners = self
            .map
            .iter()
            .filter_map(|(k, v)| {
                if v.len() == 2 {
                    return Some(*k);
                }
                None
            })
            .collect::<Vec<u32>>();

        // Help via Claude
        let corner_dist = corners
            .iter()
            .map(|c| distances(*c, &self.map))
            .collect::<Vec<_>>();

        // Distance from middle to corners is the same
        *self
            .map
            .keys()
            .find(|p| {
                corner_dist
                    .iter()
                    .all(|cd| cd.get(p) == corner_dist[0].get(p))
            })
            .unwrap()
    }
}

impl Solve for Solution {
    fn parse_input(&mut self) {
        let f = std::fs::File::open("./inputs/day6.txt").expect("a valid file");
        let f = BufReader::new(f);

        let mut map: HashMap<u32, HashSet<u32>> = HashMap::default();
        for line in f.lines() {
            let line = line.unwrap();
            let (first, rest) = line.split_once("-").unwrap();
            let first = first.parse::<u32>().unwrap();
            let rest: HashSet<_> = rest.split(",").map(|n| n.parse::<u32>().unwrap()).collect();
            for n in rest.iter() {
                map.entry(*n)
                    .and_modify(|e| {
                        e.insert(first);
                    })
                    .or_insert(HashSet::from_iter([first]));
            }

            map.entry(first)
                .and_modify(|e| e.extend(rest.iter()))
                .or_insert(rest);
        }

        self.map = map;
    }

    // Get the corners and the point with the same distance to all corners is the middle
    fn part1(&mut self) {
        let middle = self.middle_point();
        println!("Part 1: {middle}");
    }

    // Pick a corner and find a corner that isn't diagonal from it.
    // Create a local version of the grid with one of those corners as (0, 0)
    // Get point 1, 2, and 3 from the local grid and determine the transform required to get from
    // the local coords to the actual coords
    // Apply that to the whole local grid to create the real grid
    fn part2(&mut self) {
        let corners = self
            .map
            .iter()
            .filter_map(|(k, v)| {
                if v.len() == 2 {
                    return Some(*k);
                }
                None
            })
            .collect::<Vec<u32>>();

        let c1 = corners[0];
        let d1 = distances(c1, &self.map);
        let (c2, side) = corners[1..]
            .iter()
            .map(|c| (*c, d1[c]))
            .min_by_key(|(_, d)| *d)
            .unwrap();
        let d2 = distances(c2, &self.map);

        let local: HashMap<u32, (i32, i32)> = d1
            .iter()
            .map(|(id, da)| {
                let db = d2[id];
                (
                    *id,
                    (
                        (*da as i32 - db as i32 + side as i32) / 2,
                        (*da as i32 + db as i32 - side as i32) / 2,
                    ),
                )
            })
            .collect();
        let local_x = local[&1];
        let local_y = local[&2];
        let local_z = local[&3];
        let world_x = (47, 30);
        let world_y = (29, 59);
        let world_z = (56, 35);

        let (r, t) =
            solve_transform([local_x, local_y, local_z], [world_x, world_y, world_z]).unwrap();

        let world: HashMap<u32, (i32, i32)> = local
            .iter()
            .map(|(&id, &(x, y))| (id, (r[0] * x + r[1] * y + t.0, r[2] * x + r[3] * y + t.1)))
            .collect();

        println!("Part 2: {:?}", world[&2026]);
    }
}

fn solve_transform(
    local: [(i32, i32); 3],
    world: [(i32, i32); 3],
) -> Result<([i32; 4], (i32, i32)), String> {
    let sub = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0, a.1 - b.1);
    let (d1, d2) = (sub(local[1], local[0]), sub(local[2], local[0]));
    let (e1, e2) = (sub(world[1], world[0]), sub(world[2], world[0]));

    let det = d1.0 * d2.1 - d2.0 * d1.1;
    if det == 0 {
        return Err("anchors are collinear; mirror image is ambiguous".into());
    }
    let raw = [
        e1.0 * d2.1 - e2.0 * d1.1,
        e2.0 * d1.0 - e1.0 * d2.0,
        e1.1 * d2.1 - e2.1 * d1.1,
        e2.1 * d1.0 - e1.1 * d2.0,
    ];
    if raw.iter().any(|v| v % det != 0) {
        return Err("anchor coordinates don't fit the grid".into());
    }
    let r = raw.map(|v| v / det);
    let is_symmetry = r[0] * r[0] + r[2] * r[2] == 1
        && r[1] * r[1] + r[3] * r[3] == 1
        && r[0] * r[1] + r[2] * r[3] == 0;
    if !is_symmetry {
        return Err("anchor coordinates don't fit the grid".into());
    }

    let rl = (
        r[0] * local[0].0 + r[1] * local[0].1,
        r[2] * local[0].0 + r[3] * local[0].1,
    );
    Ok((r, (world[0].0 - rl.0, world[0].1 - rl.1)))
}

#[inline]
fn distances(pt: u32, map: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, usize> {
    let mut dist = HashMap::from([(pt, 0)]);
    let mut queue = VecDeque::from([pt]);
    while let Some(entry) = queue.pop_front() {
        let d = dist[&entry];
        let neighbours = map.get(&entry).unwrap();
        for n in neighbours {
            dist.entry(*n).or_insert_with(|| {
                queue.push_back(*n);
                d + 1
            });
        }
    }

    dist
}
