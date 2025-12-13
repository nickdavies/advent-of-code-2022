#![allow(unused_imports)]
advent_of_code::solution!(11);

use advent_of_code::template::RunType;
use aoc_lib::parse::preamble::*;
use std::cell::Cell;

use anyhow::{Context, Result, anyhow};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Ord, Eq, PartialEq, PartialOrd, Hash)]
enum Operation {
    AddEq(i64),
    MulEq(i64),
    SelfMul,
}

impl std::str::FromStr for Operation {
    type Err = anyhow::Error;

    fn from_str(other: &str) -> Result<Self, Self::Err> {
        let (op, param) = other
            .strip_prefix("new = old ")
            .context("failed to strip new = old")?
            .split_once(" ")
            .context("failed to split operation in two")?;

        if param == "old" {
            return Ok(Self::SelfMul);
        }

        let param: i64 = param
            .parse()
            .with_context(|| format!("failed to parse operation parameter: {}", param))?;

        if op == "*" {
            Ok(Self::MulEq(param))
        } else if op == "+" {
            Ok(Self::AddEq(param))
        } else {
            Err(anyhow!("Unknown operation: {}", op))
        }
    }
}

#[derive(Debug, Clone, Ord, Eq, PartialEq, PartialOrd, Hash)]
struct Test {
    check: i64,
    target_true: usize,
    target_false: usize,
}

#[derive(Debug, Clone, Ord, Eq, PartialEq, PartialOrd, Hash)]
struct Monkey {
    id: usize,
    operation: Operation,
    test: Test,
    inspected: usize,
}

type Items = VecDeque<i64>;

struct DataEntry(Monkey, Items);

impl<'a, I> StatelessParser<I, anyhow::Error> for DataEntry
where
    I: Iterator<Item = &'a str>,
{
    fn parse_section(mut section: I) -> Result<DataEntry> {
        let header_str = section.next().context("expected to find header line")?;
        let items_str = section.next().context("expected to find items line")?;
        let operation_str = section.next().context("expected to find operation line")?;
        let test_header_str = section
            .next()
            .context("expected to find test_header line")?;
        let if_true_str = section.next().context("expected to find if_true line")?;
        let if_false_str = section.next().context("expected to find if_false line")?;

        let monkey = Monkey {
            id: header_str
                .strip_prefix("Monkey ")
                .context("failed to strip Monkey prefix from header")?
                .strip_suffix(":")
                .context("failed to remove trailing : from header")?
                .parse()
                .context("failed to parse id")?,
            operation: operation_str
                .trim()
                .strip_prefix("Operation: ")
                .context("failed to strip operation prefix")?
                .parse()
                .context("failed to parse operation")?,
            test: Test {
                check: test_header_str
                    .trim()
                    .strip_prefix("Test: divisible by ")
                    .context("failed to strip test divisible header")?
                    .parse()
                    .context("failed to parse test divisible number")?,
                target_true: if_true_str
                    .trim()
                    .strip_prefix("If true: throw to monkey ")
                    .context("failed to strip test true prefix")?
                    .parse()
                    .context("failed to parse test true monkey")?,
                target_false: if_false_str
                    .trim()
                    .strip_prefix("If false: throw to monkey ")
                    .context("failed to strip test false prefix")?
                    .parse()
                    .context("failed to parse test false monkey")?,
            },
            inspected: 0,
        };

        let items = items_str
            .trim()
            .strip_prefix("Starting items: ")
            .context("failed oto remove item name prefix")?
            .split(", ")
            .map(|i| i.parse())
            .collect::<Result<_, std::num::ParseIntError>>()
            .context("failed to parse item name")?;

        Ok(DataEntry(monkey, items))
    }
}

enum OverflowProtection {
    Divider(i64),
    Mod(i64),
}

fn run_rounds(
    mut data: Vec<DataEntry>,
    rounds: usize,
    overflow_protection: OverflowProtection,
) -> Result<Option<usize>> {
    data.sort_by_key(|DataEntry(m, _)| m.id);

    let (mut monkeys, mut items): (Vec<Monkey>, Vec<VecDeque<i64>>) =
        data.into_iter().map(|DataEntry(m, i)| (m, i)).unzip();

    for _ in 0..rounds {
        for monkey in &mut monkeys {
            while !items[monkey.id].is_empty() {
                monkey.inspected += 1;
                let next = items[monkey.id].pop_front().unwrap();
                let next = match monkey.operation {
                    Operation::AddEq(x) => next + x,
                    Operation::MulEq(x) => next * x,
                    Operation::SelfMul => next * next,
                };
                // We don't ever need the final values, only which monkey they go to
                // so to get this we can look at the remainder of the common mulitple.
                let next = match overflow_protection {
                    OverflowProtection::Divider(divider) => next / divider,
                    OverflowProtection::Mod(common_mult) => next % common_mult,
                };

                if next % monkey.test.check == 0 {
                    items[monkey.test.target_true].push_back(next);
                } else {
                    items[monkey.test.target_false].push_back(next);
                }
            }
        }
    }

    monkeys.sort_by_key(|m| std::cmp::Reverse(m.inspected));
    Ok(Some(monkeys.iter().take(2).map(|m| m.inspected).product()))
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let data: Vec<DataEntry> = parse_input(LineGroupSplitter::blankline(), Stateless::new(), input)
        .context("failed to parse input")?;

    run_rounds(data, 20, OverflowProtection::Divider(3))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let data: Vec<DataEntry> = parse_input(LineGroupSplitter::blankline(), Stateless::new(), input)
        .context("failed to parse input")?;

    // We grap any common multiple of all the tests which keeps all the monkeys
    // remainder tests correct without having to track the precise value (which might get huge)
    let common_mult: i64 = data.iter().map(|de| de.0.test.check).product();

    run_rounds(data, 10000, OverflowProtection::Mod(common_mult))
}

#[cfg(test)]
mod tests_day_11 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(10605);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(2713310158);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
