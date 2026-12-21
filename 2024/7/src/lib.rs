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
    use std::{cmp::Reverse, collections::HashMap};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<String> {
        let plans = parse_notes_into_plans(notes)?;

        let ranks = plans
            .into_iter()
            .map(|(k, v)| {
                (
                    k,
                    v.into_iter()
                        .cycle()
                        .take(10)
                        .scan(10, |state, op| {
                            *state = op.exec(*state);

                            Some(*state)
                        })
                        .sum::<u64>(),
                )
            })
            .collect::<HashMap<_, _>>();

        let mut ids = ranks.keys().copied().collect::<Vec<_>>();
        ids.sort_unstable_by_key(|id| Reverse(ranks[id]));

        Ok(ids.join(""))
    }

    pub(super) fn part_2(notes: &str) -> Result<String> {
        let track = "S-=++=-==++=++=-=+=-=+=+=--=-=++=-==++=-+=-=+=-=+=+=++=-+==++=++=-=-=--
-                                                                     -
=                                                                     =
+                                                                     +
=                                                                     +
+                                                                     =
=                                                                     =
-                                                                     -
--==++++==+=+++-=+=-=+=-+-=+-=+-=+=-=+=--=+++=++=+++==++==--=+=++==+++-";

        let track = get_track(track)?;

        race_and_rank_plans(notes, &track, 10)
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        let track = "S+= +=-== +=++=     =+=+=--=    =-= ++=     +=-  =+=++=-+==+ =++=-=-=--
- + +   + =   =     =      =   == = - -     - =  =         =-=        -
= + + +-- =-= ==-==-= --++ +  == == = +     - =  =    ==++=    =++=-=++
+ + + =     +         =  + + == == ++ =     = =  ==   =   = =++=      *
= = + + +== +==     =++ == =+=  =  +  +==-=++ =   =++ --= + =         *
+ ==- = + =   = =+= =   =       ++--          +     =   = = =--= ==++==
=     ==- ==+-- = = = ++= +=--      ==+ ==--= +--+=-= ==- ==   =+=    =
-               = = = =   +  +  ==+ = = +   =        ++    =          -
-               = + + =   +  -  = + = = +   =        +     =          -
--==++++==+=+++-= =-= =-+-=  =+-= =-= =--   +=++=+++==     -=+=++==+++-";

        let track = get_track(track)?;

        count_winning_plans(notes, &track, 2024)
    }

    #[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
    enum Op {
        Inc,
        Dec,
        PassThrough,
        Start,
    }

    impl std::str::FromStr for Op {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "+" => Ok(Self::Inc),
                "-" => Ok(Self::Dec),
                "=" => Ok(Self::PassThrough),
                _ => Err(anyhow!("Invalid Op: {}", s)),
            }
        }
    }

    impl Op {
        fn exec(&self, operand: u64) -> u64 {
            match self {
                Self::Inc => operand + 1,
                Self::Dec => operand.saturating_sub(1),
                Self::PassThrough | Self::Start => operand,
            }
        }
    }

    fn parse_notes_into_plans(notes: &str) -> Result<HashMap<&str, Vec<Op>>> {
        notes
            .lines()
            .map(|line| {
                let Some((id, ops)) = line.split_once(':') else {
                    bail!("Cannot split input into IDs and operations: {}", line);
                };

                let ops = ops
                    .split_terminator(',')
                    .map(str::parse)
                    .collect::<Result<Vec<_>>>()?;

                Ok((id, ops))
            })
            .collect()
    }

    /// Traces the track [Op]s.
    ///
    /// The starting [Op::Start] is omitted.
    ///
    /// The finishing [Op::Start] is included because action must be taken during the race.
    ///
    /// Uses '*' to workaround the editor's trim trailing whitespace feature.
    fn get_track(track: &str) -> Result<Vec<Op>> {
        #[derive(Clone, Copy, Eq, PartialEq)]
        enum Direction {
            North,
            East,
            South,
            West,
        }

        let map = track
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let rows = map.len();
        if rows < 2 {
            bail!("Input is empty or too small");
        }

        let cols = map.first().map_or(0, Vec::len);
        if cols < 2 || !map.iter().all(|row| row.len() == cols) {
            bail!("Input is not rectangular");
        }

        if map[0][0] != 'S' || matches!(map[0][1], ' ' | '*') || matches!(map[1][0], ' ' | '*') {
            bail!("Cannot find valid start position");
        }

        let mut track = Vec::new();
        let mut next_pos = (0, 1, Direction::West); // (row, col, direction_from)

        loop {
            let (row, col, direction) = next_pos;

            match map[row][col] {
                '+' => track.push(Op::Inc),
                '-' => track.push(Op::Dec),
                '=' => track.push(Op::PassThrough),
                'S' => {
                    if direction == Direction::South {
                        track.push(Op::Start);

                        return Ok(track);
                    } else {
                        bail!("Unexpected S");
                    }
                }
                ' ' => unreachable!("Unexpected blank tile"),
                _ => bail!("Unexpected track input: {}", map[row][col]),
            }

            if direction != Direction::North && row > 0 && !matches!(map[row - 1][col], ' ' | '*') {
                next_pos = (row - 1, col, Direction::South);

                continue;
            }
            if direction != Direction::East
                && col + 1 < cols
                && !matches!(map[row][col + 1], ' ' | '*')
            {
                next_pos = (row, col + 1, Direction::West);

                continue;
            }
            if direction != Direction::South
                && row + 1 < rows
                && !matches!(map[row + 1][col], ' ' | '*')
            {
                next_pos = (row + 1, col, Direction::North);

                continue;
            }
            if direction != Direction::West && col > 0 && !matches!(map[row][col - 1], ' ' | '*') {
                next_pos = (row, col - 1, Direction::East);

                continue;
            }
        }
    }

    fn race_and_rank_plans(notes: &str, track: &[Op], loops: usize) -> Result<String> {
        let plans = parse_notes_into_plans(notes)?;

        let ranks = plans
            .into_iter()
            .map(|(k, v)| (k, collect_essence(&v, track, loops)))
            .collect::<HashMap<_, _>>();

        let mut ids = ranks.keys().copied().collect::<Vec<_>>();
        ids.sort_unstable_by_key(|id| Reverse(ranks[id]));

        Ok(ids.join(""))
    }

    fn collect_essence(plan: &[Op], track: &[Op], loops: usize) -> u64 {
        track
            .iter()
            .cycle()
            .take(loops * track.len())
            .zip(plan.iter().cycle())
            .scan(10, |state, (track_op, plan_op)| match track_op {
                Op::Inc | Op::Dec => {
                    *state = track_op.exec(*state);

                    Some(*state)
                }
                Op::PassThrough | Op::Start => {
                    *state = plan_op.exec(*state);

                    Some(*state)
                }
            })
            .sum()
    }

    fn count_winning_plans(notes: &str, track: &[Op], loops: usize) -> Result<usize> {
        let Some(rival_plan) = parse_notes_into_plans(notes)?.into_values().next() else {
            bail!("Cannot parse rival plan: {}", notes);
        };
        if rival_plan.len() != 11 {
            bail!("Unexpected length for rival plan: {}", rival_plan.len());
        }

        // As rival_plan.len() = 11 and track.len() = 340 are coprime, the loop should cycle around
        // in 11 rounds.
        let loops = loops.min(11);

        let min_essence = collect_essence(&rival_plan, track, loops);

        Ok(formulate_plans()
            .filter(|plan| collect_essence(plan, track, loops) > min_essence)
            .count())
    }

    fn formulate_plans() -> impl Iterator<Item = [Op; 11]> {
        // Generate multiset permutation using Algorithm L.
        std::iter::successors(
            // Must start sorted.
            Some([
                Op::Inc,
                Op::Inc,
                Op::Inc,
                Op::Inc,
                Op::Inc,
                Op::Dec,
                Op::Dec,
                Op::Dec,
                Op::PassThrough,
                Op::PassThrough,
                Op::PassThrough,
            ]),
            |state| {
                let j = (0..10).rfind(|&j| state[j] < state[j + 1])?;
                let k = (j + 1..11).rfind(|&k| state[j] < state[k])?;

                let mut state = *state;
                state.swap(j, k);

                let mut left = j + 1;
                let mut right = 10;
                while left < right {
                    state.swap(left, right);
                    left += 1;
                    right -= 1;
                }

                Some(state)
            },
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const NOTES: &str = "A:+,-,=,=
B:+,=,-,+
C:=,-,+,+
D:=,=,=,+";

        #[test]
        fn example_1() -> Result<()> {
            assert_eq!(part_1(NOTES)?, "BDCA");

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let track = "S+===
-   +
=+=-+";

            let track = get_track(track)?;

            assert_eq!(race_and_rank_plans(NOTES, &track, 10)?, "DCBA");

            Ok(())
        }
    }
}
