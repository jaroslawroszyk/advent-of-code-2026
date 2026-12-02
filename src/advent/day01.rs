use super::*;
use std::collections::HashMap;

/*
There are only six more types of things that the Elves need to find and load on the train before it can depart. All of the crates, tanks, boxes, and bins are labeled with the ID number of the type of thing they contain; the Elves have even found a list of each container's ID number (your puzzle input) for you to reference.

Unfortunately, although there was clearly a careful inventory management system at work here once, those records seem to have been lost, and so nobody remembers what each ID actually means.

You approach a group of Elves searching for the contraptions, gizmos, and apparatuses. They have had no luck searching through the hundreds of crates, but one of the Elves seems to recall that they used to have a lot of apparatuses and gizmos and contraptions.

Maybe there's a faster way to find what they're looking for: identify the three most common IDs in the list. For example:

57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
In this list, the three most common IDs are 76, 57, and 43. Surely, these are the IDs for the gizmos, contraptions, and apparatuses! (Multiplying these IDs together gives 186276.)

Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?

Your puzzle answer was 26547168.

--- Part Two ---

That worked perfectly! The Elves quickly locate all the contraptions, apparatuses, and gizmos they need.

While they're loaded onto the train, you go to help the Elves looking for the remaining three types of things they need: thingamabobs, thingamajigs, and screws. One of the Elves vaguely recalls her grandfather complaining about how he had to walk all the way across the shed every time he needed a thingamajig, thingamabob, or a screw, since there were always so few containers of each.

This time, you'll need to identify the three least common IDs in the list. In the example list above, the three least common IDs are 45, 78, and 55; these multiply together to produce 193050.

Analyze your list of IDs again. What do you get if you multiply together the three IDs which appear least often?

Your puzzle answer was 44242704.
*/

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
