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

    fn part1(&mut self) {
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
    }

    fn part2(&mut self) {}
}

fn distances(pt: u32, map: &HashMap<u32, HashSet<u32>>) {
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
}
