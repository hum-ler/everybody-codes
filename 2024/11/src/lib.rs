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
    use std::collections::HashMap;

    use anyhow::{Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<u64> {
        let conversions = parse_notes_into_conversions(notes)?;

        Ok(count_termites(
            "A",
            4,
            &conversions,
            &mut Default::default(),
        ))
    }

    pub(super) fn part_2(notes: &str) -> Result<u64> {
        let conversions = parse_notes_into_conversions(notes)?;

        Ok(count_termites(
            "Z",
            10,
            &conversions,
            &mut Default::default(),
        ))
    }

    pub(super) fn part_3(notes: &str) -> Result<u64> {
        let conversions = parse_notes_into_conversions(notes)?;

        let mut cache = Default::default();

        let populations = conversions
            .keys()
            .map(|termite| count_termites(termite, 20, &conversions, &mut cache))
            .collect::<Vec<_>>();

        let Some(max) = populations.iter().max() else {
            bail!("Cannot find maximum population");
        };
        let Some(min) = populations.iter().min() else {
            bail!("Cannot find minimum population");
        };

        Ok(max - min)
    }

    fn parse_notes_into_conversions(notes: &str) -> Result<HashMap<&str, Vec<&str>>> {
        notes
            .lines()
            .map(|line| {
                let Some((from, tos)) = line.split_once(':') else {
                    bail!("Cannot split input into from and tos: {}", line);
                };

                let tos = tos.split_terminator(',').collect::<Vec<_>>();

                Ok((from, tos))
            })
            .collect()
    }

    fn count_termites<'a>(
        termite: &'a str,
        days_left: u8,
        conversions: &HashMap<&'a str, Vec<&'a str>>,
        cache: &mut HashMap<(&'a str, u8), u64>,
    ) -> u64 {
        if let Some(cached) = cache.get(&(termite, days_left)) {
            return *cached;
        }

        if days_left == 0 {
            return 1;
        }

        let total_termites = conversions
            .get(&termite)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|termite| count_termites(termite, days_left - 1, conversions, cache))
            .sum();

        *cache.entry((termite, days_left)).or_insert(total_termites)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "A:B,C
B:C,A
C:A";

            assert_eq!(part_1(notes)?, 8);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "A:B,C
B:C,A,A
C:A";

            assert_eq!(part_3(notes)?, 268815);

            Ok(())
        }
    }
}
