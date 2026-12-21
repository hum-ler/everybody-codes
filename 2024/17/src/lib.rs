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

    pub(super) fn part_1(notes: &str) -> Result<usize> {
        // See https://en.wikipedia.org/wiki/Minimum_spanning_tree and
        // https://en.wikipedia.org/wiki/Prim's_algorithm.

        let stars = parse_notes_into_stars(notes)?;

        let constellations = split_stars_into_constellations(&stars, None)?;
        if constellations.len() != 1 {
            bail!("Created more than 1 constellation");
        }

        Ok(constellations[0])
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        let stars = parse_notes_into_stars(notes)?;

        let mut constellations = split_stars_into_constellations(&stars, Some(5))?;
        if constellations.len() < 3 {
            bail!("Cannot create at least 3 constellations");
        }

        constellations.sort_unstable();

        Ok(constellations.into_iter().rev().take(3).product())
    }

    /// (row, col)
    type Star = (usize, usize);

    fn parse_notes_into_stars(notes: &str) -> Result<Vec<Star>> {
        let stars = notes
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices().filter_map(move |(col, ch)| match ch {
                    '*' => Some(Ok((row, col))),
                    '.' => None,
                    _ => Some(Err(anyhow!("Invalid tile: {}", ch))),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        if stars.is_empty() {
            bail!("Input is empty");
        }

        Ok(stars)
    }

    fn manhattan_distance(star: &Star, other: &Star) -> usize {
        star.0.abs_diff(other.0) + star.1.abs_diff(other.1)
    }

    /// Splits the given [Star]s into constellations.
    ///
    /// Use `max_distance` to limit the maximum distance between stars in a brilliant constellation.
    /// If `max_distance` is None, then all the stars will be placed into 1 constellation.
    ///
    /// Returns the sizes of the constellations.
    fn split_stars_into_constellations(
        stars: &[Star],
        max_distance: Option<usize>,
    ) -> Result<Vec<usize>> {
        let mut constellations = Vec::new();
        let mut free_stars = stars.to_vec();

        while !free_stars.is_empty() {
            constellations.push(find_constellation(&mut free_stars, max_distance)?);
        }

        Ok(constellations)
    }

    /// Extracts a constellation from the set of given free [Star]s.
    ///
    /// [Star]s that form the new constellation will be removed from `free_stars`.
    ///
    /// Use `max_distance` to limit the maximum distance between [Star]s in a brilliant
    /// constellation. If `max_distance` is None, then all the [Star]s will be placed into the same
    /// constellation.
    ///
    /// Returns the size of the constellation.
    fn find_constellation(
        free_stars: &mut Vec<Star>,
        max_distance: Option<usize>,
    ) -> Result<usize> {
        let Some(seed) = free_stars.pop() else {
            bail!("Cannot pick seed");
        };

        // Gather candidate edges.
        // Note that candidates shares the same index into free_stars.
        let mut candidates = free_stars
            .iter()
            .map(|free_star| manhattan_distance(free_star, &seed))
            .collect::<Vec<_>>();

        let mut connected_stars = 1;
        let mut connected_distance = 0;

        while let Some((index, distance)) = candidates.iter().enumerate().min_by_key(|t| t.1) {
            // Check whether there no more candidates that are close enough.
            if max_distance.is_some_and(|max_distance| max_distance < *distance) {
                break;
            }

            let last_connected_star = free_stars.swap_remove(index);
            connected_distance += candidates.swap_remove(index);
            connected_stars += 1;

            // Update candidate edges, now that last_connected_star is part of the connected set.
            for (distance, free_star) in candidates.iter_mut().zip(free_stars.iter()) {
                *distance = (*distance).min(manhattan_distance(&last_connected_star, free_star));
            }
        }

        Ok(connected_stars + connected_distance)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "*...*
..*..
.....
.....
*.*..";

            assert_eq!(part_1(notes)?, 16);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = ".......................................
..*.......*...*.....*...*......**.**...
....*.................*.......*..*..*..
..*.........*.......*...*.....*.....*..
......................*........*...*...
..*.*.....*...*.....*...*........*.....
.......................................";

            assert_eq!(part_3(notes)?, 15624);

            Ok(())
        }
    }
}
