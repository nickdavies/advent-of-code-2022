advent_of_code::solution!(12);

use advent_of_code::template::RunType;

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use anyhow::{Context, Result};
use aoc_lib::grid::{Direction, Location, Map};

fn build_cost_map(map: &Map<u32>, end: &Location) -> Map<Option<usize>> {
    let mut to_visit = BinaryHeap::new();
    to_visit.push((Reverse(0), 0_usize, end.clone()));

    let mut cost_map = map.transform(|_, _| None);

    while !to_visit.is_empty() {
        let (_, dist, current) = to_visit.pop().unwrap();
        if let Some(existing_dist) = cost_map.get(&current) {
            if existing_dist <= &dist {
                continue;
            }
        }
        *cost_map.get_mut(&current) = Some(dist);
        let current_height = map.get(&current);
        for direction in Direction::all() {
            if let Some(next) = map.go_direction(&current, direction) {
                if *current_height <= map.get(&next) + 1 {
                    to_visit.push((Reverse(dist + 1), dist + 1, next.clone()))
                }
            }
        }
    }

    cost_map
}

fn setup(input: &str) -> Result<(Map<u32>, Map<Option<usize>>, Location)> {
    let mut heights: Map<u32> = Map::parse(input, |c| Ok::<u32, ()>(c as u32)).unwrap();

    let start = heights
        .find(|(_, c)| **c == 'S' as u32)
        .context("failed to find start")?;
    let end = heights
        .find(|(_, c)| **c == 'E' as u32)
        .context("failed to end start")?;

    *heights.get_mut(&start) = 'a' as u32;
    *heights.get_mut(&end) = 'z' as u32;

    let cost_map = build_cost_map(&heights, &end);

    Ok((heights, cost_map, start))
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let (_, cost_map, start) = setup(input)?;

    let dist = cost_map
        .get(&start)
        .context("expected to find route from end")?;
    Ok(Some(dist))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let (heights, cost_map, _) = setup(input)?;
    let mut best: Option<usize> = None;
    for row in heights.iter() {
        for (loc, v) in row {
            if *v == 'a' as u32 {
                if let Some(dist) = cost_map.get(&loc) {
                    best = Some(std::cmp::min(best.unwrap_or(*dist), *dist));
                }
            }
        }
    }

    let dist = best.unwrap();
    Ok(Some(dist))
}

#[cfg(test)]
mod tests_day_12 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(31);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(29);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
