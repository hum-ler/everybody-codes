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
    use std::collections::{HashMap, HashSet, VecDeque};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<i32> {
        let steps = notes
            .split_terminator(',')
            .map(str::parse::<Step>)
            .collect::<Result<Vec<_>>>()?;

        let mut curr_height = 0;
        let mut max_height = 0;

        for step in steps {
            match step {
                Step::Upward(d) => {
                    curr_height += d;
                    max_height = max_height.max(curr_height);
                }
                Step::Downward(d) => {
                    curr_height -= d;
                }
                _ => {}
            }
        }

        Ok(max_height)
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        let branches = notes
            .split_terminator('\n')
            .map(|s| {
                s.split_terminator(',')
                    .map(str::parse::<Step>)
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;

        let (occupied_segments, _) = get_occupied_segments_and_leaves(branches);

        Ok(occupied_segments.len())
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let branches = notes
            .split_terminator('\n')
            .map(|s| {
                s.split_terminator(',')
                    .map(str::parse::<Step>)
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;

        let (occupied_segments, leaves) = get_occupied_segments_and_leaves(branches);

        let trunk_segments = occupied_segments
            .iter()
            .filter_map(|pos| (pos.x == 0 && pos.z == 0).then_some(*pos))
            .collect::<Vec<_>>();

        // Because leaves.len() is small, it is much faster to just do a bfs from every leaf,
        // compared to a bfs from every trunk_segment, or individual trunk_segment -> leaf searches.

        let Some(leaf_distances_table) = leaves
            .iter()
            .map(|leaf| {
                bfs_leaf_to_trunk_segment_distances(leaf, &trunk_segments, &occupied_segments)
            })
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot determine distances for all leaves");
        };

        (0..trunk_segments.len())
            .map(|index| {
                leaf_distances_table
                    .iter()
                    .map(|leaf_distances| leaf_distances[index])
                    .sum()
            })
            .min()
            .context("Cannot determine minimum murkiness")
    }

    enum Step {
        Upward(i32),
        Downward(i32),
        Right(i32),
        Left(i32),
        Forward(i32),
        Backward(i32),
    }

    impl std::str::FromStr for Step {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with('U') {
                let Some(segments) = s.strip_prefix('U') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Upward(segments.parse()?))
            } else if s.starts_with('D') {
                let Some(segments) = s.strip_prefix('D') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Downward(segments.parse()?))
            } else if s.starts_with('R') {
                let Some(segments) = s.strip_prefix('R') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Right(segments.parse()?))
            } else if s.starts_with('L') {
                let Some(segments) = s.strip_prefix('L') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Left(segments.parse()?))
            } else if s.starts_with('F') {
                let Some(segments) = s.strip_prefix('F') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Forward(segments.parse()?))
            } else if s.starts_with('B') {
                let Some(segments) = s.strip_prefix('B') else {
                    bail!("Cannot extract segments from input: {}", s);
                };

                Ok(Self::Backward(segments.parse()?))
            } else {
                Err(anyhow!("Invalid step: {}", s))
            }
        }
    }

    #[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
    struct Pos {
        x: i32,
        y: i32,
        z: i32,
    }

    fn get_occupied_segments_and_leaves(branches: Vec<Vec<Step>>) -> (HashSet<Pos>, HashSet<Pos>) {
        let mut occupied_segments = HashSet::new();
        let mut leaves = HashSet::new();

        for branch in branches {
            let mut curr_pos = Pos::default();

            for step in branch {
                match step {
                    Step::Upward(d) => {
                        for y in curr_pos.y + 1..=curr_pos.y + d {
                            occupied_segments.insert(Pos { y, ..curr_pos });
                        }

                        curr_pos.y += d;
                    }
                    Step::Downward(d) => {
                        for y in curr_pos.y - d..curr_pos.y {
                            occupied_segments.insert(Pos { y, ..curr_pos });
                        }

                        curr_pos.y -= d;
                    }
                    Step::Right(d) => {
                        for x in curr_pos.x + 1..=curr_pos.x + d {
                            occupied_segments.insert(Pos { x, ..curr_pos });
                        }

                        curr_pos.x += d;
                    }
                    Step::Left(d) => {
                        for x in curr_pos.x - d..curr_pos.x {
                            occupied_segments.insert(Pos { x, ..curr_pos });
                        }

                        curr_pos.x -= d;
                    }
                    Step::Forward(d) => {
                        for z in curr_pos.z + 1..=curr_pos.z + d {
                            occupied_segments.insert(Pos { z, ..curr_pos });
                        }

                        curr_pos.z += d;
                    }
                    Step::Backward(d) => {
                        for z in curr_pos.z - d..curr_pos.z {
                            occupied_segments.insert(Pos { z, ..curr_pos });
                        }

                        curr_pos.z -= d;
                    }
                }
            }

            leaves.insert(curr_pos);
        }

        (occupied_segments, leaves)
    }

    fn bfs_leaf_to_trunk_segment_distances(
        leaf: &Pos,
        trunk_segments: &[Pos],
        occupied_segments: &HashSet<Pos>,
    ) -> Option<Vec<u32>> {
        let mut distances = HashMap::new();
        let mut trunk_segments_discovered = 0;

        let mut queue = VecDeque::from([(*leaf, 0)]);

        while let Some((pos, distance)) = queue.pop_front() {
            let Pos { x, y, z } = pos;

            if distances.contains_key(&pos) {
                continue;
            } else if x == 0 && z == 0 {
                trunk_segments_discovered += 1;
            }

            distances.entry(pos).or_insert(distance);

            if trunk_segments_discovered == trunk_segments.len() {
                break;
            }

            queue.extend(
                [
                    Pos { x: x - 1, y, z },
                    Pos { x: x + 1, y, z },
                    Pos { x, y: y - 1, z },
                    Pos { x, y: y + 1, z },
                    Pos { x, y, z: z - 1 },
                    Pos { x, y, z: z + 1 },
                ]
                .into_iter()
                .filter(|pos| occupied_segments.contains(pos))
                .map(|pos| (pos, distance + 1)),
            );
        }

        trunk_segments
            .iter()
            .map(|trunk_segment| distances.get(trunk_segment).copied())
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            assert_eq!(part_1("U5,R3,D2,L5,U4,R5,D2")?, 7);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "U5,R3,D2,L5,U4,R5,D2
U6,L1,D2,R3,U2,L1";

            assert_eq!(part_2(notes)?, 32);

            Ok(())
        }

        #[test]
        fn example_3_a() -> Result<()> {
            let notes = "U5,R3,D2,L5,U4,R5,D2
U6,L1,D2,R3,U2,L1";

            assert_eq!(part_3(notes)?, 5);

            Ok(())
        }

        #[test]
        fn example_3_b() -> Result<()> {
            let notes = "U20,L1,B1,L2,B1,R2,L1,F1,U1
U10,F1,B1,R1,L1,B1,L1,F1,R2,U1
U30,L2,F1,R1,B1,R1,F2,U1,F1
U25,R1,L2,B1,U1,R2,F1,L2
U16,L1,B1,L1,B3,L1,B1,F1";

            assert_eq!(part_3(notes)?, 46);

            Ok(())
        }
    }
}
