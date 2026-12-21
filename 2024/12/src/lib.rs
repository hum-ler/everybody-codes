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
        // If a projectile launches from segment at (x_s, y_s) with power p, it must intercept the
        // falling line at (x_s + 2p, y_s + p).
        //
        // For a target at (x_t, y_t), m = -1:
        //    y - y_t = -(x - x_t)
        // =>       y = -x + x_t + y_t
        // => y_s + p = -(x_s + 2p) + x_t + y_t
        // =>      3p = x_t + y_t - x_s - y_s
        // =>       p = ((x_t + y_t) - (x_s + y_s)) / 3
        //
        // We can precalculate (x_t + y_t) and (x_s + y_s) as constant values.

        let targets = parse_notes_into_targets(notes)?;

        // [(x + y, segment_num)]
        let segments = [
            (SEGMENT_A.0 + SEGMENT_A.1, 1usize),
            (SEGMENT_B.0 + SEGMENT_B.1, 2),
            (SEGMENT_C.0 + SEGMENT_C.1, 3),
        ];

        targets
            .into_iter()
            .map(|(target, multiplier)| {
                if let Some((segment, segment_num)) = segments
                    .iter()
                    .find(|(segment, _)| *segment < target && (target - segment) % 3 == 0)
                {
                    Ok(multiplier * segment_num * (target - segment) / 3)
                } else {
                    Err(anyhow!("Cannot hit target ({}) from any segment", target))
                }
            })
            .sum()
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        part_1(notes)
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        // Prioritise:
        // 1. Maximum y of impact position.
        // 2. Minimum rank of projectile.
        //
        // Time of flight of projectile <= time of flight of meteor
        //
        // Flight of meteor: p_m = p_0 - t
        //
        // 3 main scenarios:
        // 1. Meteor spawn diagonally above a segment (y >= x).
        // 2. Meteor flies long enough to meet a horizontal projectile.
        // 3. Meteor files long enough to meet a falling projectile (projectile starts dropping from
        //    same height as meteor, forming a "v").
        //
        // Scenarios       1 2 3 --
        //                / / /   |
        //               / / /    |  2/3 y_diff <= t
        //              * / /     |
        //             /-* /     --
        //            /   *       |  1/3 y_diff = p
        //           S     \     --
        //          =============
        //           | | |   |
        //           |-|-|---|
        //            p p
        //           |---|---|
        //            1/2 1/2 x_diff

        let meteors = parse_notes_into_meteors(notes)?;

        meteors
            .into_iter()
            .map(|pos| match pos {
                (x, y) if x + 2 == y => direct_flight_rank(SEGMENT_C, 3, pos),
                (x, y) if x + 1 == y => direct_flight_rank(SEGMENT_B, 2, pos),
                (x, y) if x == y => direct_flight_rank(SEGMENT_A, 1, pos),
                _ => {
                    let Some(lowest_rank) = [(SEGMENT_A, 1), (SEGMENT_B, 2), (SEGMENT_C, 3)]
                        .into_iter()
                        .filter_map(|(segment_pos, segment_num)| {
                            try_flight_rank(segment_pos, segment_num, pos)
                        })
                        .min()
                    else {
                        bail!("Cannot hit meteor {:?} from any segment", pos);
                    };

                    Ok(lowest_rank)
                }
            })
            .sum()
    }

    /// (x, y)
    type Pos = (usize, usize);

    const SEGMENT_A: Pos = (1, 1);
    const SEGMENT_B: Pos = (1, 2);
    const SEGMENT_C: Pos = (1, 3);

    /// Parses the notes into targets.
    ///
    /// [(x + y, multiplier)]
    fn parse_notes_into_targets(notes: &str) -> Result<Vec<(usize, usize)>> {
        if !notes.is_ascii() {
            bail!("Input is not ASCII");
        }

        let lines = notes.lines().rev().collect::<Vec<_>>();
        if lines.len() < 2 && !lines[0].chars().all(|ch| ch == '=') {
            bail!("Invalid input: {}", notes);
        }

        let cols = lines[0].len();
        if !lines.iter().all(|line| line.len() == cols) {
            bail!("Input is not rectangular");
        }

        lines
            .into_iter()
            .enumerate()
            .skip(1)
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(x, ch)| match ch {
                        'T' => Some(Ok((x + y, 1))),
                        'H' => Some(Ok((x + y, 2))),
                        'A' | 'B' | 'C' | '.' => None,
                        _ => Some(Err(anyhow!("Invalid tile: {}", ch))),
                    })
            })
            .collect()
    }

    fn parse_notes_into_meteors(notes: &str) -> Result<Vec<Pos>> {
        notes
            .lines()
            .map(|line| {
                let Some((x, y)) = line.split_once(' ') else {
                    bail!("Cannot split input into x and y: {}", line);
                };

                let x = x.parse::<usize>()?;
                let y = y.parse::<usize>()?;

                Ok((SEGMENT_A.0 + x, SEGMENT_A.1 + y))
            })
            .collect()
    }

    fn direct_flight_rank(segment_pos: Pos, segment_num: usize, meteor_pos: Pos) -> Result<usize> {
        let (_, y_s) = segment_pos;
        let (_, y_m) = meteor_pos;

        if y_m <= y_s {
            bail!("Meteor cannot spawn at or lower than segment");
        }

        Ok(segment_num * (y_m - y_s) / 2)
    }

    fn try_flight_rank(segment_pos: Pos, segment_num: usize, meteor_pos: Pos) -> Option<usize> {
        let (x_s, y_s) = segment_pos;
        let (x_m, y_m) = meteor_pos;

        if x_m <= x_s || y_m <= y_s {
            return None;
        }

        let x_diff = x_m - x_s;
        let y_diff = y_m - y_s;

        todo!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = ".............
.C...........
.B......T....
.A......T.T..
=============";

            assert_eq!(part_1(notes)?, 13);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = ".............
.C...........
.B......H....
.A......T.H..
=============";

            assert_eq!(part_2(notes)?, 22);

            Ok(())
        }

        #[test]
        fn example_3_a() -> Result<()> {
            let notes = "6 5
6 7
10 5";

            assert_eq!(part_3(notes)?, 11);

            Ok(())
        }

        #[test]
        fn example_3_b() -> Result<()> {
            assert_eq!(part_3("5 5")?, 2);

            Ok(())
        }
    }
}
