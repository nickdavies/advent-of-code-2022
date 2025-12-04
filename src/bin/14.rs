#![allow(unused_imports)]
advent_of_code::solution!(14);

use advent_of_code::template::RunType;
use anyhow::{Context, Result, anyhow};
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

fn build_map(
    data: Vec<Vec<(usize, usize)>>,
    width_margins: usize,
    fill_lowest: bool,
) -> Result<(Map<Point>, usize)> {
    let mut min_col = None;
    let mut max_col = None;
    let mut max_row = None;
    for row in &data {
        for (col, row) in row {
            min_col = Some(std::cmp::min(min_col.unwrap_or(col), col));
            max_col = Some(std::cmp::max(max_col.unwrap_or(col), col));
            max_row = Some(std::cmp::max(max_row.unwrap_or(row), row));
        }
    }

    let raw_min_col = *min_col.context("failed to find min_col")?;
    let raw_max_col = *max_col.context("failed to get max_col")?;
    let max_row = max_row.context("failed to find max_row")?;

    let range = raw_max_col - raw_min_col + 1;
    let margin = width_margins * (range + 2);
    let cols = ((width_margins * 2) + 1) * (range + 2);
    let min_col = raw_min_col - margin;

    let mut map = Map::from_dimensions(max_row + 3, cols + 2, |loc| {
        if fill_lowest && loc.0 == max_row + 2 {
            Point::Rock
        } else {
            Point::Empty
        }
    });

    for row in data.iter() {
        for pair in row.windows(2) {
            let start = map
                .get_location(pair[0].1, pair[0].0 - min_col)
                .context("failed to get start location")?;
            let end = map
                .get_location(pair[1].1, pair[1].0 - min_col)
                .context("failed to get end location")?;

            let dir = start
                .direction_between(&end)
                .context("failed to calculate direction")?;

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
    Ok((map, min_col))
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let data: Vec<Vec<(usize, usize)>> = parse_input(
        LineSplitter,
        SplitDelim(ParseTuple2(ParseFromStr, ParseFromStr, ","), " -> "),
        input,
    )
    .context("failed to parse data")?;

    let (mut map, min_col) = build_map(data, 0, false).context("failed to setup map")?;

    let mut out = 0;
    let sand_start = Location(0, 500 - min_col);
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

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let data: Vec<Vec<(usize, usize)>> = parse_input(
        LineSplitter,
        SplitDelim(ParseTuple2(ParseFromStr, ParseFromStr, ","), " -> "),
        input,
    )
    .context("failed to parse data")?;

    let (mut map, min_col) = build_map(data, 3, true).context("failed to setup map")?;

    //print_map(&map, None);

    let mut spilled = false;
    let mut out = 0;
    let sand_start = Location(0, 500 - min_col);
    while map.get(&sand_start) == &Point::Empty {
        match place_sand(&map, sand_start.clone()) {
            Some(new_sand) => {
                *map.get_mut(&new_sand) = Point::Sand;
            }
            None => {
                spilled = true;
                break;
            }
        }
        out += 1;
    }

    if spilled {
        return Err(anyhow!("sand spilled out the side still"));
    }

    Ok(Some(out))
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
        let expected = Some(93);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
