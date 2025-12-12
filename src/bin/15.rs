#![allow(unused_imports)]
advent_of_code::solution!(15);

use std::collections::BTreeSet;

use advent_of_code::template::RunType;
use anyhow::{Context, Result, anyhow};
use aoc_lib::grid::{Direction, Location, Map, UnboundLocation};
use aoc_lib::parse::preamble::*;
use aoc_lib::ranges::{InclusiveRange, merge_inclusive_ranges};
use itertools::{EitherOrBoth, Itertools};
use std::str::FromStr;

pub fn parse(input: &str) -> Result<Vec<(UnboundLocation, UnboundLocation)>> {
    let parse_xy = || {
        ParseTuple2(
            StripPrefix(ParseFromStr, "x="),
            StripPrefix(ParseFromStr, "y="),
            ", ",
        )
    };

    let data: Vec<((i64, i64), (i64, i64))> = parse_input(
        LineSplitter,
        ParseTuple2(
            StripPrefix(parse_xy(), "Sensor at "),
            StripPrefix(parse_xy(), " closest beacon is at "),
            ":",
        ),
        input,
    )?;

    Ok(data
        .into_iter()
        .map(|((sx, sy), (bx, by))| (UnboundLocation(sx, sy), UnboundLocation(bx, by)))
        .collect())
}

fn build_for_y(
    target_y: i64,
    sensors: &[(UnboundLocation, UnboundLocation)],
) -> (Vec<InclusiveRange<i64>>, BTreeSet<i64>) {
    let mut ranges = Vec::new();
    let mut beacon_cols: BTreeSet<i64> = BTreeSet::new();
    for (sensor, beacon) in sensors {
        if beacon.1 == target_y {
            beacon_cols.insert(beacon.0);
        }
        let row_dist = target_y.abs_diff(sensor.1);
        let dist = sensor.manhattan_dist(&beacon);
        // If our target row is further away than the distance
        // between the becon and the sensor it has no effect on this row
        let remaining = dist as i64 - row_dist as i64;
        if remaining <= 0 {
            continue;
        }
        ranges.push(InclusiveRange {
            start: sensor.0 - remaining,
            end: sensor.0 + remaining + 1,
        });
    }

    (merge_inclusive_ranges(ranges), beacon_cols)
}

pub fn part_one(input: &str, run_type: RunType) -> Result<Option<i64>, anyhow::Error> {
    let target_y: i64 = match run_type {
        RunType::Example => 10,
        RunType::Real => 2000000,
    };

    let sensors = parse(input).context("failed to parse input")?;
    let (merged_ranges, beacon_cols) = build_for_y(target_y, &sensors);

    let mut out: i64 = 0;
    for range in merged_ranges {
        out += range.end - range.start;
        for beacon in &beacon_cols {
            let included = range.includes(*beacon);
            if included {
                out -= 1;
            }
        }
    }
    Ok(Some(out))
}

fn find_special_range(
    max_y: i64,
    sensors: &[(UnboundLocation, UnboundLocation)],
) -> Option<(i64, (Vec<InclusiveRange<i64>>, BTreeSet<i64>))> {
    for i in 0..=max_y {
        let (merged_ranges, beacon_cols) = build_for_y(i, &sensors);
        if merged_ranges.len() != 1 {
            return Some((i, (merged_ranges, beacon_cols)));
        }
    }
    None
}

pub fn part_two(input: &str, run_type: RunType) -> Result<Option<i64>, anyhow::Error> {
    let target_y: i64 = match run_type {
        RunType::Example => 20,
        RunType::Real => 4000000,
    };

    let sensors = parse(input).context("failed to parse input")?;
    let (y, (ranges, beacons)) =
        find_special_range(target_y, &sensors).context("failed to find special range")?;
    if ranges.len() != 2 {
        return Err(anyhow!(
            "got unusual ranges result at {y}: {ranges:?}, {beacons:?}"
        ));
    }

    Ok(Some(ranges[0].end * 4000000 + y))
}

#[cfg(test)]
mod tests_day_15 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(26);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(56000011);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
