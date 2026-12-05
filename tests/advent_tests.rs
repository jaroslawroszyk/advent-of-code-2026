/// Each entry `dayXX: (part_one, part_two)` checks the puzzle against `assets/examples/dayXX.txt`.
macro_rules! advent_tests {
    ($($name:ident: ($expect_one:expr, $expect_two:expr),)*) => {$(
        mod $name {
            use aoc::{dispatch, load_example};

            fn day() -> u8 {
                stringify!($name).trim_start_matches("day").parse().unwrap()
            }

            #[test]
            fn part_one() {
                assert_eq!(dispatch(day()).part_one(&load_example(day())), $expect_one);
            }

            #[test]
            fn part_two() {
                assert_eq!(dispatch(day()).part_two(&load_example(day())), $expect_two);
            }
        }
    )*};
}

advent_tests! {
    day01: ("186276", "193050"),
    day02: ("16", "32"),
    day03: ("91", "196"),
    day04: ("16", "29"),
}
