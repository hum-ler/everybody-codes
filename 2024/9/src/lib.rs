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
    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<usize> {
        let uniq_stamps = [1, 3, 5, 10];

        sum_min_beetles(notes, &uniq_stamps)
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        let uniq_stamps = [1, 3, 5, 10, 15, 16, 20, 24, 25, 30];

        sum_min_beetles(notes, &uniq_stamps)
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        let uniq_stamps = [
            1, 3, 5, 10, 15, 16, 20, 24, 25, 30, 37, 38, 49, 50, 74, 75, 100, 101,
        ];

        let brightnesses = notes
            .lines()
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()?;

        let Some(max_brightness) = brightnesses.iter().max() else {
            bail!("Cannot find maximum brightness");
        };

        let table = build_min_beetles_table(50 + *max_brightness / 2, &uniq_stamps);

        brightnesses
            .into_iter()
            .map(|brightness| min_split_beetles(brightness, &table))
            .sum::<Option<_>>()
            .context("Cannot find all minimum split beetles")
    }

    fn sum_min_beetles(notes: &str, uniq_stamps: &[usize]) -> Result<usize> {
        let brightnesses = notes
            .lines()
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()?;

        let Some(max_brightness) = brightnesses.iter().max() else {
            bail!("Cannot find maximum brightness");
        };

        let table = build_min_beetles_table(*max_brightness, uniq_stamps);

        Ok(brightnesses
            .into_iter()
            .map(|brightness| table[brightness])
            .sum())
    }

    fn build_min_beetles_table(brightness: usize, uniq_stamps: &[usize]) -> Vec<usize> {
        let mut table = vec![usize::MAX; brightness + 1];
        table[0] = 0;

        for &stamp in uniq_stamps {
            for brightness in stamp..=brightness {
                table[brightness] = table[brightness].min(table[brightness - stamp] + 1);
            }
        }

        table
    }

    fn min_split_beetles(brightness: usize, table: &[usize]) -> Option<usize> {
        //    a + b = brightness, a >= b, a - b <= 100
        // =>          brightness - a <=  a <= 100 + brightness - a
        // =>              brightness <= 2a <= 100 + brightness
        // =>          brightness / 2 <=  a <= 50 + brightness / 2
        // => ceiling(brightness / 2) <=  a <= 50 + floor(brightness / 2)
        (brightness.div_ceil(2)..=50 + brightness / 2)
            .map(|a| table[a] + table[brightness - a])
            .min()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "2
4
7
16";

            assert_eq!(part_1(notes)?, 10);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "33
41
55
99";

            assert_eq!(part_2(notes)?, 10);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "156488
352486
546212";

            assert_eq!(part_3(notes)?, 10449);

            Ok(())
        }
    }
}
