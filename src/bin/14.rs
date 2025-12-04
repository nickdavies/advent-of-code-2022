#![allow(unused_imports)]
advent_of_code::solution!(14);

use advent_of_code::template::RunType;
use anyhow::{anyhow, Context, Result};
use aoc_lib::grid::{Direction, Location, Map};
use aoc_lib::parse::preamble::*;
use itertools::{EitherOrBoth, Itertools};
use std::str::FromStr;

#[derive(Debug, PartialEq, Clone)]
enum Point {
    Empty,
    Rock,
    Sand,
}

fn place_sand(map: &Map<Point>, mut sand: Location) -> Option<Location> {
    loop {
        // map.print(|t, l| {
        //     if l == sand {
        //         'o'
        //     } else {
        //         match t {
        //             Point::Empty => '.',
        //             Point::Rock => '#',
        //             Point::Sand => '+',
        //         }
        //     }
        // });
        let next = map.go_direction(&sand, &Direction::South)?;
        if map.get(&next) == &Point::Empty {
            sand = next;
            continue;
        }

        let down_left = map.go_direction(&next, &Direction::West)?;
        if map.get(&down_left) == &Point::Empty {
            sand = down_left;
            continue;
        }
        let down_right = map.go_direction(&next, &Direction::East)?;
        if map.get(&down_right) == &Point::Empty {
            sand = down_right;
            continue;
        }
        // We can't go in any direction so we rest here
        return Some(sand);
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let data: Vec<Vec<(usize, usize)>> = parse_input(
        LineSplitter,
        SplitDelim(ParseTuple2(ParseFromStr, ParseFromStr, ","), " -> "),
        input,
    )
    .context("failed to parse data")?;

    let mut min_x = None;
    let mut max_x = None;
    let mut max_y = None;
    for row in &data {
        for (x, y) in row {
            min_x = Some(std::cmp::min(min_x.unwrap_or(x), x));
            max_x = Some(std::cmp::max(max_x.unwrap_or(x), x));
            max_y = Some(std::cmp::max(max_y.unwrap_or(y), y));
        }
    }

    let min_x = min_x.context("failed to find min_x")?;
    let max_y = max_y.context("failed to find max_y")?;

    let rows = max_x.context("failed to get max_x")? - min_x + 1;
    // println!("min_x={min_x}, max_x={max_x:?}, max_y={max_y}, rows={rows}");

    let mut map = Map::from_dimensions(max_y + 1, rows, |_| Point::Empty);

    for row in data.iter() {
        for pair in row.windows(2) {
            let start = Location(pair[0].1, pair[0].0 - min_x);
            let end = Location(pair[1].1, pair[1].0 - min_x);

            let dir = start
                .direction_between(&end)
                .context("failed to calculate direction")?;

            // println!("{start:?} -> {end:?} ({dir:?})");

            let mut cur = start;
            while cur != end {
                *map.get_mut(&cur) = Point::Rock;
                cur = map
                    .go_direction(&cur, &dir)
                    .context("failed to setup initial grid")?;
            }
            *map.get_mut(&end) = Point::Rock;
        }
    }
    // println!("min_x={min_x:?}, max_x={max_x:?}, max_y={max_y:?}");
    // map.print(|t, _| match t {
    //     Point::Empty => '.',
    //     Point::Rock => '#',
    //     Point::Sand => '+',
    // });

    let mut out = 0;
    let sand_start = Location(0, 500 - min_x);
    while map.get(&sand_start) == &Point::Empty {
        match place_sand(&map, sand_start.clone()) {
            Some(new_sand) => {
                *map.get_mut(&new_sand) = Point::Sand;
            }
            None => break,
        }
        out += 1;
    }

    Ok(Some(out))
}

pub fn part_two(_input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    Ok(None)
}

#[cfg(test)]
mod tests_day_14 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(24);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = None;
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
