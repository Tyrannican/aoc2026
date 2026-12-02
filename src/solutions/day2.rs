use super::Solve;
use std::{collections::HashMap, hash::Hash, io::Read};

const PATTERN_LEN: usize = 6;

#[repr(i8)]
#[derive(Hash, Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<i8> for Color {
    fn from(value: i8) -> Self {
        match value {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            value => unreachable!("can't be reached - {value}"),
        }
    }
}

impl Color {
    fn from_byte(byte: u8) -> Self {
        match byte {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            ch => panic!("invalid char: {}", ch as char),
        }
    }
}

#[derive(Default)]
pub struct Solution {
    program: Vec<Color>,
    counts: HashMap<Color, usize>,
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
        let mut f = std::fs::File::open("./inputs/day2.txt").expect("this is fine");
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).expect("file");

        let mut map = HashMap::new();
        let buf = buf.trim_ascii_end();
        self.program = buf
            .into_iter()
            .map(|c| {
                let color = Color::from_byte(*c);
                map.entry(color).and_modify(|v| *v += 1).or_insert(1);
                color
            })
            .collect();

        self.counts = map;
    }

    fn part1(&mut self) {
        let steps = count_steps(&self.program);
        println!("Part 1: {steps}");
    }

    fn part2(&mut self) {
        let total_counts = self.counts.values().sum::<usize>();
        let mut program: Vec<Color> = Vec::with_capacity(total_counts);

        for color in [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ] {
            let Some(count) = self.counts.get(&color) else {
                continue;
            };

            let totals = vec![color; *count];
            program.extend(totals);
        }

        let steps = count_steps(&program);
        println!("Part 2: {steps}");
    }
}

#[inline]
fn count_steps(program: &[Color]) -> u32 {
    let mut steps: u32 = 0;
    let mut current = Color::Red;
    for c in program {
        let diff = current as i8 - *c as i8;
        let next = if diff > 0 {
            PATTERN_LEN as i8 - diff
        } else if diff < 0 {
            diff.abs()
        } else {
            PATTERN_LEN as i8
        };

        current = *c;
        steps += next as u32;
    }

    steps
}
