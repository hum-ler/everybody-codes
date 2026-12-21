use std::fmt::Display;

use anyhow::Result;

pub fn part_1(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(notes)?))
}

pub fn part_2(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(notes)?))
}

pub fn part_3(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_3(notes)?))
}

mod solution {
    use std::collections::{HashMap, VecDeque};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<String> {
        let branches = parse_notes_into_branches(notes)?;

        let fruit_paths = bfs_all_fruit_paths(&branches)?;

        let mut lengths: HashMap<_, Vec<_>> = Default::default();

        for fruit_path in fruit_paths {
            lengths
                .entry(fruit_path.len())
                .or_default()
                .push(fruit_path);
        }

        lengths
            .values()
            .find(|v| v.len() == 1)
            .and_then(|v| v.first())
            .map(|v| v.iter().copied().collect::<String>())
            .context("Cannot find fruit path with unique length")
    }

    pub(super) fn part_2(notes: &str) -> Result<String> {
        let branches = parse_notes_into_branches(notes)?;

        let fruit_paths = bfs_all_fruit_paths(&branches)?;

        let mut lengths: HashMap<_, Vec<_>> = Default::default();

        for fruit_path in fruit_paths {
            lengths
                .entry(fruit_path.len())
                .or_default()
                .push(fruit_path);
        }

        lengths
            .values()
            .find(|v| v.len() == 1)
            .and_then(|v| v.first())
            .and_then(|v| condense_path(v))
            .context("Cannot find fruit path with unique length")
    }

    pub(super) fn part_3(notes: &str) -> Result<String> {
        part_2(notes)
    }

    fn parse_notes_into_branches(notes: &str) -> Result<HashMap<&str, Vec<&str>>> {
        notes
            .lines()
            .map(|line| {
                let Some((parent, children)) = line.split_once(':') else {
                    bail!("Cannot split into into parent and children: {}", line);
                };

                let children = children.split_terminator(',').collect::<Vec<_>>();

                Ok((parent, children))
            })
            .collect()
    }

    fn bfs_all_fruit_paths<'a>(
        branches: &HashMap<&'a str, Vec<&'a str>>,
    ) -> Result<Vec<Vec<&'a str>>> {
        const MAX_ITERATIONS: usize = 20000;

        let mut fruit_paths = Vec::new();
        let mut queue = VecDeque::from([vec!["RR"]]);

        for _ in 0..MAX_ITERATIONS {
            let Some(path) = queue.pop_front() else {
                return Ok(fruit_paths);
            };

            let Some(next_branches) = path
                .last()
                .and_then(|prev_branch| branches.get(prev_branch))
            else {
                continue;
            };

            for &next_branch in next_branches {
                if matches!(next_branch, "BUG" | "ANT") {
                    continue;
                }

                let mut path = path.clone();
                path.push(next_branch);

                if next_branch == "@" {
                    fruit_paths.push(path);
                } else {
                    queue.push_back(path);
                }
            }
        }

        Err(anyhow!("Reached max iterations"))
    }

    fn condense_path(path: &[&str]) -> Option<String> {
        path.iter().map(|s| s.chars().next()).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "RR:A,B,C
A:D,E
B:F,@
C:G,H
D:@
E:@
F:@
G:@
H:@";

            assert_eq!(part_1(notes)?, "RRB@");

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let path = vec!["RR", "ABAB", "CDCD", "EFEF", "ROLO", "@"];

            assert_eq!(
                condense_path(&path).context("Cannot condense path")?,
                "RACER@"
            );

            Ok(())
        }
    }
}
