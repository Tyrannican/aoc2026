use super::Solve;
use std::io::Read;

const PATTERN_LEN: usize = 6;

#[repr(i8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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
        let buf = buf.trim_ascii_end();
        self.program = buf.into_iter().map(|c| Color::from_byte(*c)).collect();
    }

    fn part1(&mut self) {
        let mut steps: u32 = 0;
        let mut current = Color::Red;
        for c in &self.program {
            let diff = current as i8 - *c as i8;
            let next = if diff > 0 {
                PATTERN_LEN as i8 - diff
            } else if diff < 0 {
                diff.abs()
            } else {
                PATTERN_LEN as i8
            };

            if next < 0 {
                dbg!(current, c, next);
            }
            current = *c;
            steps += next as u32;
        }

        println!("Part 1: {steps}");
    }

    fn part2(&mut self) {}
}
