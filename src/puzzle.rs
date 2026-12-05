use crate::advent::*;

pub trait Puzzle {
    fn part_one(&self, data: &str) -> String;
    fn part_two(&self, data: &str) -> String;
}

pub fn dispatch(day: u8) -> Box<dyn Puzzle> {
    match day {
        1 => Box::new(day01::Day01),
        2 => Box::new(day02::Day02),
        3 => Box::new(day03::Day03),
        4 => Box::new(day04::Day04),
        _ => unimplemented!("day {day} is not solved yet"),
    }
}
