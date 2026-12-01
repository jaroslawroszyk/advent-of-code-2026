use super::*;
use std::collections::HashMap;

#[derive(Default, Debug)]
struct Elves {
    contraptions: u64,
    gizmos: u64,
    apparatuses: u64,
}

impl Elves {
    fn from_entries(entries: &[(u32, u32)]) -> Self {
        Self {
            contraptions: entries.first().map_or(0, |e| u64::from(e.0)),
            gizmos: entries.get(1).map_or(0, |e| u64::from(e.0)),
            apparatuses: entries.get(2).map_or(0, |e| u64::from(e.0)),
        }
    }

    fn multiply(&self) -> u64 {
        self.contraptions * self.gizmos * self.apparatuses
    }
}
pub struct Day01;

impl Puzzle for Day01 {
    fn part_one(&self, data: &str) -> String {
        solve(data, true)
    }

    fn part_two(&self, data: &str) -> String {
        solve(data, false)
    }
}

fn solve(data: &str, descending: bool) -> String {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for number in data.lines().filter_map(|line| line.trim().parse().ok()) {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<(u32, u32)> = counts.into_iter().collect();

    if descending {
        entries.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
    } else {
        entries.sort_unstable_by_key(|&(_, count)| count);
    }

    Elves::from_entries(&entries).multiply().to_string()
}
