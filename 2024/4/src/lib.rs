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
    use anyhow::{Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let heights = notes
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let Some(&min) = heights.iter().min() else {
            bail!("Cannot find minimum height");
        };

        Ok(heights
            .into_iter()
            .fold(0, |acc, height| acc + height - min))
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let mut heights = notes
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        // Find the median.
        heights.sort_unstable();
        let median = heights[heights.len() / 2];

        Ok(heights
            .into_iter()
            .fold(0, |acc, height| acc + height.abs_diff(median)))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "3
4
7
8";

            assert_eq!(part_1(notes)?, 10);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "2
4
5
6
8";

            assert_eq!(part_3(notes)?, 8);

            Ok(())
        }
    }
}
