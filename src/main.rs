use aoc::{dispatch, load_input};
use clap::Parser;

/// Solver of 2026 Advent of Code puzzles
#[derive(Parser)]
#[command(about)]
struct Args {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
}

fn main() {
    let day = Args::parse().day;
    let (puzzle, input) = (dispatch(day), load_input(day));

    println!("{:*^60}", format!(" Advent of Code 2026 - Day {day} "));
    println!("Part one {:.>51}", format!(" {}", puzzle.part_one(&input)));
    println!("Part two {:.>51}", format!(" {}", puzzle.part_two(&input)));
}
