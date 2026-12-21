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
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let mut area = notes.parse::<Area>()?;

        let mut next_depth = 2;

        while dig_with_4_way_check(&mut area, next_depth) > 0 {
            next_depth += 1;
        }

        Ok(area.depths.into_iter().flatten().sum())
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let mut area = notes.parse::<Area>()?;

        let mut next_depth = 2;

        while dig_with_8_way_check(&mut area, next_depth) > 0 {
            next_depth += 1;
        }

        Ok(area.depths.into_iter().flatten().sum())
    }

    struct Area {
        depths: Vec<Vec<u32>>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Area {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let depths = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(0),
                            '#' => Ok(1),
                            _ => Err(anyhow!("Invalid tile: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;
            if depths.is_empty() {
                bail!("Input is empty");
            }

            let rows = depths.len();
            let cols = depths.first().map_or(0, Vec::len);
            if cols == 0 || !depths.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            Ok(Self { depths, rows, cols })
        }
    }

    fn dig_with_4_way_check(area: &mut Area, next_depth: u32) -> u32 {
        if next_depth < 2 {
            return 0;
        }

        let neighbour_min_depth = next_depth - 1;
        let mut units_dug = 0;

        for row in 1..area.rows - 1 {
            for col in 1..area.cols - 1 {
                if area.depths[row][col] < neighbour_min_depth {
                    continue;
                }

                if [
                    (row - 1, col),
                    (row, col + 1),
                    (row + 1, col),
                    (row, col - 1),
                ]
                .into_iter()
                .all(|(row, col)| area.depths[row][col] >= neighbour_min_depth)
                {
                    area.depths[row][col] = next_depth;
                    units_dug += 1;
                }
            }
        }

        units_dug
    }

    fn dig_with_8_way_check(area: &mut Area, next_depth: u32) -> u32 {
        if next_depth < 2 {
            return 0;
        }

        let neighbour_min_depth = next_depth - 1;
        let mut units_dug = 0;

        for row in 1..area.rows - 1 {
            for col in 1..area.cols - 1 {
                if area.depths[row][col] < neighbour_min_depth {
                    continue;
                }

                if [
                    (row - 1, col),
                    (row - 1, col + 1),
                    (row, col + 1),
                    (row + 1, col + 1),
                    (row + 1, col),
                    (row + 1, col - 1),
                    (row, col - 1),
                    (row - 1, col - 1),
                ]
                .into_iter()
                .all(|(row, col)| area.depths[row][col] >= neighbour_min_depth)
                {
                    area.depths[row][col] = next_depth;
                    units_dug += 1;
                }
            }
        }

        units_dug
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const NOTES: &str = "..........
..###.##..
...####...
..######..
..######..
...####...
..........";

        #[test]
        fn example_1() -> Result<()> {
            assert_eq!(part_1(NOTES)?, 35);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            assert_eq!(part_3(NOTES)?, 29);

            Ok(())
        }
    }
}
