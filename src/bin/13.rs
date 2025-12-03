#![allow(unused_imports)]
advent_of_code::solution!(13);

use advent_of_code::template::RunType;
use anyhow::{anyhow, Context, Result};
use aoc_lib::parse::preamble::*;
use itertools::{EitherOrBoth, Itertools};
use std::str::FromStr;

#[derive(Debug, Clone)]
pub enum Entry {
    Value(u64),
    List(Vec<Box<Entry>>),
}

impl Entry {
    fn compare(&self, other: &Self) -> std::cmp::Ordering {
        let mut tmp_list = Vec::new();
        let (list_a, list_b) = match (self, other) {
            (Entry::Value(a), Entry::Value(b)) => {
                return a.cmp(b);
            }
            (Entry::List(a), Entry::Value(b)) => {
                tmp_list.push(Box::new(Entry::Value(*b)));
                (a, &tmp_list)
            }
            (Entry::Value(a), Entry::List(b)) => {
                tmp_list.push(Box::new(Entry::Value(*a)));
                (&tmp_list, b)
            }
            (Entry::List(a), Entry::List(b)) => (a, b),
        };

        for item in list_a.iter().zip_longest(list_b.iter()) {
            match item {
                EitherOrBoth::Both(a, b) => {
                    let sub = a.compare(b);
                    if sub != std::cmp::Ordering::Equal {
                        return sub;
                    }
                }
                EitherOrBoth::Left(_) => {
                    return std::cmp::Ordering::Greater;
                }
                EitherOrBoth::Right(_) => {
                    return std::cmp::Ordering::Less;
                }
            }
        }
        std::cmp::Ordering::Equal
    }

    fn consume_list(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<Self> {
        let next = chars.next().context("expected non-empty input")?;
        if next != '[' {
            return Err(anyhow!("expected top level to be an open ["));
        }

        let mut out = Vec::new();
        loop {
            let new = match chars.peek() {
                Some('[') => Entry::consume_list(chars)?,
                Some('0'..='9') => {
                    Entry::Value(Self::consume_digits(chars).context("failed to parse int")?)
                }
                Some(',') => {
                    chars.next();
                    continue;
                }
                Some(']') => break,
                Some(other) => {
                    return Err(anyhow!("got unexpected character: {}", other));
                }
                None => break,
            };
            out.push(Box::new(new));
        }
        let last = chars.next().context("expected to find end char")?;
        if last != ']' {
            return Err(anyhow!("expected top level to end with a close ]"));
        }

        Ok(Entry::List(out))
    }

    fn consume_digits(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<u64> {
        let mut s = String::new();
        while let Some(char) = chars.peek() {
            if char.is_ascii_digit() {
                s.push(chars.next().unwrap());
            } else {
                break;
            }
        }
        s.parse().context("failed to parse int")
    }
}

impl FromStr for Entry {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut chars = input.chars().peekable();
        Entry::consume_list(&mut chars)
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let data: Vec<(Entry, Entry)> = parse_input(
        LineGroupSplitter::blankline(),
        ParseSectionTuple2(ParseFromStr, ParseFromStr),
        input,
    )
    .context("failed to parse input")?;
    let mut out: u32 = 0;
    for (idx, (a, b)) in data.iter().enumerate() {
        let cmp = a.compare(b);
        if cmp == std::cmp::Ordering::Less {
            out += idx as u32 + 1;
        }
    }
    Ok(Some(out))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let data_pairs: Vec<(Entry, Entry)> = parse_input(
        LineGroupSplitter::blankline(),
        ParseSectionTuple2(ParseFromStr, ParseFromStr),
        input,
    )
    .context("failed to parse input")?;

    let mut data = Vec::new();
    for (a, b) in data_pairs {
        data.push(a);
        data.push(b);
    }

    let k1 = Entry::List(vec![Box::new(Entry::List(vec![Box::new(Entry::Value(2))]))]);
    data.push(k1.clone());
    let k2 = Entry::List(vec![Box::new(Entry::List(vec![Box::new(Entry::Value(6))]))]);
    data.push(k2.clone());

    data.sort_by(|a, b| a.compare(b));

    let mut k1_idx = None;
    let mut k2_idx = None;

    for (idx, a) in data.iter().enumerate() {
        if a.compare(&k1) == std::cmp::Ordering::Equal {
            k1_idx = Some(idx as u64);
        } else if a.compare(&k2) == std::cmp::Ordering::Equal {
            k2_idx = Some(idx as u64);
        }
    }

    let k1_idx = k1_idx.context("expected to find k1")? + 1;
    let k2_idx = k2_idx.context("expected to find k2")? + 1;

    Ok(Some(k1_idx * k2_idx))
}

#[cfg(test)]
mod tests_day_13 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(13);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(140);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
