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
        notes.chars().try_fold(0, |acc, ch| match ch {
            'A' => Ok(acc),
            'B' => Ok(acc + 1),
            'C' => Ok(acc + 3),
            _ => Err(anyhow!("Invalid creature: {}", ch)),
        })
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        let creatures = notes.chars().collect::<Vec<_>>();
        if creatures.len() & 1 == 1 {
            bail!("Input does not split into pairs");
        }

        creatures
            .chunks(2)
            .map(|chunk| {
                let &[creature, other] = chunk else {
                    bail!("Invalid chunk: {:?}", chunk);
                };

                let mut potions = potions_required(creature)?;
                potions += potions_required(other)?;

                if is_creature(creature) && is_creature(other) {
                    potions += 2;
                }

                Ok(potions)
            })
            .sum()
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let creatures = notes.chars().collect::<Vec<_>>();
        if creatures.len() % 3 != 0 {
            bail!("Input does not split into groups of 3");
        }

        creatures
            .chunks(3)
            .map(|chunk| {
                let &[creature_1, creature_2, creature_3] = chunk else {
                    bail!("Invalid chunk: {:?}", chunk);
                };

                let mut potions = potions_required(creature_1)?;
                potions += potions_required(creature_2)?;
                potions += potions_required(creature_3)?;

                let creatures_in_chunk = is_creature(creature_1) as u32
                    + is_creature(creature_2) as u32
                    + is_creature(creature_3) as u32;

                potions += match creatures_in_chunk {
                    2 => 2,
                    3 => 6,
                    _ => 0,
                };

                Ok(potions)
            })
            .sum()
    }

    fn potions_required(creature: char) -> Result<u32> {
        match creature {
            'A' | 'x' => Ok(0),
            'B' => Ok(1),
            'C' => Ok(3),
            'D' => Ok(5),
            _ => Err(anyhow!("Invalid creature: {}", creature)),
        }
    }

    fn is_creature(creature: char) -> bool {
        ('A'..='D').contains(&creature)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "ABBAC";

            assert_eq!(part_1(notes)?, 5);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "AxBCDDCAxD";

            assert_eq!(part_2(notes)?, 28);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "xBxAAABCDxCC";

            assert_eq!(part_3(notes)?, 30);

            Ok(())
        }
    }
}
