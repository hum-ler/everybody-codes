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
    use anyhow::{Context, Result, anyhow, bail};
    use pathfinding::prelude::dijkstra;

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let chamber = notes.parse::<Chamber>()?;

        let Some(start) = chamber.starts.first() else {
            bail!("Cannot get starting point");
        };

        dijkstra(
            start,
            |node| successors(node, &chamber),
            |node| *node == chamber.end,
        )
        .map(|t| t.1)
        .context("Cannot find shortest path")
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let chamber = notes.parse::<Chamber>()?;

        dijkstra(
            &chamber.end,
            |node| successors(node, &chamber),
            |node| chamber.starts.contains(node),
        )
        .map(|t| t.1)
        .context("Cannot find shortest path")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Chamber {
        platforms: Vec<Vec<Option<u32>>>,
        starts: Vec<Pos>,
        end: Pos,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Chamber {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut starts = Vec::new();
            let mut end = None;

            let platforms = s
                .lines()
                .enumerate()
                .map(|(row, line)| {
                    line.char_indices()
                        .map(|(col, ch)| match ch {
                            '#' | ' ' => Ok(None),
                            ch if ch.is_ascii_digit() => Ok(ch.to_digit(10)),
                            'S' => {
                                starts.push((row, col));

                                Ok(Some(0))
                            }
                            'E' => {
                                end = Some((row, col));

                                Ok(Some(0))
                            }
                            _ => Err(anyhow!("Invalid platform: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            if starts.is_empty() {
                bail!("Cannot find platform S");
            }

            let Some(end) = end else {
                bail!("Cannot find platform E");
            };

            let rows = platforms.len();
            let cols = platforms.first().map_or(0, Vec::len);
            if rows == 0 || cols == 0 || !platforms.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular")
            }

            Ok(Self {
                platforms,
                starts,
                end,
                rows,
                cols,
            })
        }
    }

    fn successors(node: &Pos, chamber: &Chamber) -> Vec<(Pos, u32)> {
        let (row, col) = *node;

        let mut successors = Vec::new();

        if let Some(prev_level) = chamber.platforms[row][col] {
            if row > 0
                && let Some(next_level) = chamber.platforms[row - 1][col]
            {
                successors.push((
                    (row - 1, col),
                    level_change_cost(prev_level, next_level) + 1,
                ));
            }
            if col + 1 < chamber.cols
                && let Some(next_level) = chamber.platforms[row][col + 1]
            {
                successors.push((
                    (row, col + 1),
                    level_change_cost(prev_level, next_level) + 1,
                ));
            }
            if row + 1 < chamber.rows
                && let Some(next_level) = chamber.platforms[row + 1][col]
            {
                successors.push((
                    (row + 1, col),
                    level_change_cost(prev_level, next_level) + 1,
                ));
            }
            if col > 0
                && let Some(next_level) = chamber.platforms[row][col - 1]
            {
                successors.push((
                    (row, col - 1),
                    level_change_cost(prev_level, next_level) + 1,
                ));
            }
        }

        successors
    }

    /// Calculates the cost of level change.
    fn level_change_cost(from: u32, to: u32) -> u32 {
        let abs_diff = to.abs_diff(from);

        abs_diff.min(10 - abs_diff)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "#######
#6769##
S50505E
#97434#
#######";

            assert_eq!(part_1(notes)?, 28);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "SSSSSSSSSSS
S674345621S
S###6#4#18S
S53#6#4532S
S5450E0485S
S##7154532S
S2##314#18S
S971595#34S
SSSSSSSSSSS";

            assert_eq!(part_3(notes)?, 14);

            Ok(())
        }
    }
}
