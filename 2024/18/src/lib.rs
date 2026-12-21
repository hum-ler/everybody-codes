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
    use std::collections::VecDeque;

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let farm = notes.parse::<Farm>()?;
        if farm.starts.is_empty() {
            bail!("Cannot find any start position");
        }

        let distances = bfs_distances(&farm, &farm.starts);

        let Some(palm_distances) = farm
            .cells
            .iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, ch)| (*ch == 'P').then_some((row, col)))
            })
            .map(|(row, col)| distances[row][col])
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot find distance to all palm trees");
        };

        palm_distances
            .into_iter()
            .max()
            .context("Cannot find distance to furthest palm tree")
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let farm = notes.parse::<Farm>()?;

        let channel_positions = farm
            .cells
            .iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, ch)| (*ch == '.').then_some((row, col)))
            })
            .collect::<Vec<_>>();

        let palm_positions = farm
            .cells
            .iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, ch)| (*ch == 'P').then_some((row, col)))
            })
            .collect::<Vec<_>>();

        // palm_positions.len() is much smaller than channel_positions.len().

        let Some(combined_distances) =
            combine_bfs_distances_from_palm_trees(&farm, &palm_positions)
        else {
            bail!("Cannot get combined bfs distance from palm trees");
        };

        // Filter by channel only.
        channel_positions
            .into_iter()
            .filter_map(|(row, col)| combined_distances[row][col])
            .min()
            .context("Cannot find minimum combined distance")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Farm {
        cells: Vec<Vec<char>>,
        starts: Vec<Pos>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Farm {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let cells = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let rows = cells.len();
            if rows == 0 {
                bail!("Input is empty");
            }

            let cols = cells.first().map_or(0, Vec::len);
            if cols == 0 || !cells.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            let mut starts = Vec::new();

            for (row, chars) in cells.iter().enumerate() {
                if chars[0] == '.' {
                    starts.push((row, 0));
                }
                if chars[cols - 1] == '.' {
                    starts.push((row, cols - 1));
                }
            }

            Ok(Self {
                cells,
                starts,
                rows,
                cols,
            })
        }
    }

    fn bfs_distances(farm: &Farm, starts: &[Pos]) -> Vec<Vec<Option<u32>>> {
        let mut distances = vec![vec![None; farm.cols]; farm.rows];

        let mut queue = VecDeque::from_iter(starts.iter().map(|pos| (*pos, 0)));

        while let Some(((row, col), distance)) = queue.pop_front() {
            if distances[row][col].is_some_and(|existing_distance| existing_distance <= distance) {
                continue;
            }

            distances[row][col] = Some(distance);

            if row > 0 && farm.cells[row - 1][col] != '#' {
                queue.push_back(((row - 1, col), distance + 1));
            }
            if col + 1 < farm.cols && farm.cells[row][col + 1] != '#' {
                queue.push_back(((row, col + 1), distance + 1));
            }
            if row + 1 < farm.rows && farm.cells[row + 1][col] != '#' {
                queue.push_back(((row + 1, col), distance + 1));
            }
            if col > 0 && farm.cells[row][col - 1] != '#' {
                queue.push_back(((row, col - 1), distance + 1));
            }
        }

        distances
    }

    /// Combines the outputs from running [bfs_distances] on palm tree positions by summing up the
    /// distance values.
    fn combine_bfs_distances_from_palm_trees(
        farm: &Farm,
        palm_positions: &[Pos],
    ) -> Option<Vec<Vec<Option<u32>>>> {
        palm_positions
            .iter()
            .map(|palm_pos| bfs_distances(farm, &[*palm_pos]))
            .reduce(|mut acc, distances| {
                for row in 0..farm.rows {
                    for col in 0..farm.cols {
                        acc[row][col] = acc[row][col].zip(distances[row][col]).map(|(a, b)| a + b)
                    }
                }

                acc
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "##########
..#......#
#.P.####P#
#.#...P#.#
##########";

            assert_eq!(part_1(notes)?, 11);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "#######################
...P..P...#P....#.....#
#.#######.#.#.#.#####.#
#.....#...#P#.#..P....#
#.#####.#####.#########
#...P....P.P.P.....P#.#
#.#######.#####.#.#.#.#
#...#.....#P...P#.#....
#######################";

            assert_eq!(part_2(notes)?, 21);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "##########
#.#......#
#.P.####P#
#.#...P#.#
##########";

            assert_eq!(part_3(notes)?, 12);

            Ok(())
        }
    }
}
