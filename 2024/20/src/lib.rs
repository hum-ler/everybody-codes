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

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let map = notes.parse::<Map>()?;

        // Assume that max altitude > 1000 after 100 steps.
        let max_altitudes = record_max_altitudes_from_simulation(&map, 100, 1000);

        max_altitudes
            .into_iter()
            .flatten()
            .flatten()
            .max()
            .context("Cannot determine max altitudes")
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        let map = notes.parse::<Map>()?;

        shortest_distance_from_simulation(&map, 10000, 10000)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let map = notes.parse::<Map>()?;
        if map.cols < 3 {
            bail!("Map not wide enough");
        }

        // Note that for both the example and the notes, the first row is entirely empty (except for
        // the 2 walls and 'S'). We pad the map so that we land on the "first row" of the next map.
        let mut extended_map = map.clone();
        extended_map.segments.push(vec!['.'; map.cols]);
        if let Some(ch) = extended_map
            .segments
            .last_mut()
            .and_then(|row| row.first_mut())
        {
            *ch = '#';
        }
        if let Some(ch) = extended_map
            .segments
            .last_mut()
            .and_then(|row| row.last_mut())
        {
            *ch = '#';
        }
        extended_map.rows += 1;

        // Minimum altitude loss look up table. Rows = from_col, columns = to_col.
        let altitude_losses = (1..map.cols - 1)
            .map(|col| {
                extended_map.start = (0, col);
                let max_altitudes =
                    record_max_altitudes_from_simulation(&extended_map, u32::MAX, 384400);

                let Some(col_altitudes) = max_altitudes.last() else {
                    bail!("Cannot pull the extended row");
                };

                Ok(col_altitudes
                    .iter()
                    .filter_map(|altitude| altitude.and_then(|d| 384400u32.checked_sub(d)))
                    .collect::<Vec<_>>())
            })
            .collect::<Result<Vec<_>>>()?;

        // Track the minimum altitude required to go from S to a particular column, adding one map
        // at a time, stopping ahead of last map so that we can simulate the rest of the flight.
        let mut min_altitude_to_reach_col = altitude_losses[map.start.1 - 1].to_owned();
        let mut distance = map.rows;
        let Some(buffer) = altitude_losses.iter().flatten().min().map(|d| d * 2) else {
            bail!("Cannot set buffer");
        };

        while min_altitude_to_reach_col
            .iter()
            .any(|altitude| *altitude < 384400 - buffer)
        {
            min_altitude_to_reach_col = (0..altitude_losses.len())
                .filter_map(|target_col| {
                    (0..altitude_losses.len())
                        .map(|other_col| {
                            min_altitude_to_reach_col[other_col]
                                + altitude_losses[other_col][target_col]
                        })
                        .min()
                })
                .collect();

            distance += map.rows;
        }

        // Simulate the final maps of altitude drops.
        let simulation_starts_and_altitudes = min_altitude_to_reach_col
            .into_iter()
            .enumerate()
            .filter(|(_, altitude)| *altitude < 384400)
            .map(|(index, altitude)| ((0, index + 1), 384400 - altitude))
            .collect::<Vec<_>>();

        let map_length = 3;
        let mut extended_map = map.clone();
        extended_map.segments = extended_map
            .segments
            .into_iter()
            .cycle()
            .take(map.rows * map_length)
            .collect();
        extended_map.rows *= map_length;

        simulation_starts_and_altitudes
            .into_iter()
            .map(|(start_pos, start_altitude)| {
                landing_distance_from_simulation(&extended_map, start_pos, start_altitude)
                    + distance as u32
            })
            .max()
            .context("Cannot get maximum distance")
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone)]
    struct Map {
        segments: Vec<Vec<char>>,
        start: Pos,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let segments = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let Some(start) = segments.iter().enumerate().find_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .find_map(|(col, ch)| (*ch == 'S').then_some((row, col)))
            }) else {
                bail!("Cannot find S");
            };

            let rows = segments.len();

            let cols = segments.first().map_or(0, Vec::len);
            if cols == 0 || !segments.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            Ok(Self {
                segments,
                start,
                rows,
                cols,
            })
        }
    }

    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    fn record_max_altitudes_from_simulation(
        map: &Map,
        start_time: u32,
        start_altitude: u32,
    ) -> Vec<Vec<Option<u32>>> {
        // Records the maximum altitude in 4 directions.
        let mut max_altitude = vec![vec![[None; 4]; map.cols]; map.rows];

        let mut queue = VecDeque::from([(map.start, start_altitude, Direction::Down, start_time)]);

        while let Some(((row, col), altitude, direction, time)) = queue.pop_front() {
            if max_altitude[row][col][direction as usize]
                .is_some_and(|max_altitude| max_altitude >= altitude)
            {
                continue;
            }

            max_altitude[row][col][direction as usize] = Some(altitude);

            if time == 0 {
                continue;
            }

            if row > 0 && direction != Direction::Down {
                match map.segments[row - 1][col] {
                    '+' => queue.push_back((
                        (row - 1, col),
                        altitude.saturating_add(1),
                        Direction::Up,
                        time - 1,
                    )),
                    '-' => queue.push_back((
                        (row - 1, col),
                        altitude.saturating_sub(2),
                        Direction::Up,
                        time - 1,
                    )),
                    ch if ch == '.' || ch.is_ascii_uppercase() => queue.push_back((
                        (row - 1, col),
                        altitude.saturating_sub(1),
                        Direction::Up,
                        time - 1,
                    )),
                    _ => {}
                }
            }
            if col + 1 < map.cols && direction != Direction::Left {
                match map.segments[row][col + 1] {
                    '+' => queue.push_back((
                        (row, col + 1),
                        altitude.saturating_add(1),
                        Direction::Right,
                        time - 1,
                    )),
                    '-' => queue.push_back((
                        (row, col + 1),
                        altitude.saturating_sub(2),
                        Direction::Right,
                        time - 1,
                    )),
                    ch if ch == '.' || ch.is_ascii_uppercase() => queue.push_back((
                        (row, col + 1),
                        altitude.saturating_sub(1),
                        Direction::Right,
                        time - 1,
                    )),
                    _ => {}
                }
            }
            if row + 1 < map.rows && direction != Direction::Up {
                match map.segments[row + 1][col] {
                    '+' => queue.push_back((
                        (row + 1, col),
                        altitude.saturating_add(1),
                        Direction::Down,
                        time - 1,
                    )),
                    '-' => queue.push_back((
                        (row + 1, col),
                        altitude.saturating_sub(2),
                        Direction::Down,
                        time - 1,
                    )),
                    ch if ch == '.' || ch.is_ascii_uppercase() => queue.push_back((
                        (row + 1, col),
                        altitude.saturating_sub(1),
                        Direction::Down,
                        time - 1,
                    )),
                    _ => {}
                }
            }
            if col > 0 && direction != Direction::Right {
                match map.segments[row][col - 1] {
                    '+' => queue.push_back((
                        (row, col - 1),
                        altitude.saturating_add(1),
                        Direction::Left,
                        time - 1,
                    )),
                    '-' => queue.push_back((
                        (row, col - 1),
                        altitude.saturating_sub(2),
                        Direction::Left,
                        time - 1,
                    )),
                    ch if ch == '.' || ch.is_ascii_uppercase() => queue.push_back((
                        (row, col - 1),
                        altitude.saturating_sub(1),
                        Direction::Left,
                        time - 1,
                    )),
                    _ => {}
                }
            }
        }

        // Flatten the 4 directions into a single value.
        max_altitude
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|directional_altitudes| directional_altitudes.into_iter().flatten().max())
                    .collect()
            })
            .collect()
    }

    fn shortest_distance_from_simulation(
        map: &Map,
        start_altitude: u32,
        target_altitude: u32,
    ) -> Result<u32> {
        // Records the maximum altitude in 4 directions, then 0-3 points of interest.
        let mut max_altitude = vec![vec![[[None; 4]; 4]; map.cols]; map.rows];

        // [(pos, altitude, direction, points_of_interest, distance)]
        let mut queue = VecDeque::from([(map.start, start_altitude, Direction::Down, 0, 0)]);

        while let Some(((row, col), altitude, direction, points_of_interest, distance)) =
            queue.pop_front()
        {
            if (row, col) == map.start && distance != 0 {
                // Check for completion.
                if altitude >= target_altitude && points_of_interest == 3 {
                    return Ok(distance);
                } else {
                    continue;
                }
            }

            if max_altitude[row][col][direction as usize][points_of_interest]
                .is_some_and(|max_altitude| max_altitude >= altitude)
            {
                continue;
            }

            max_altitude[row][col][direction as usize][points_of_interest] = Some(altitude);

            if row > 0 && direction != Direction::Down {
                match map.segments[row - 1][col] {
                    '#' => {}
                    '.' | 'S' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(1),
                            Direction::Up,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '+' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_add(1),
                            Direction::Up,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(2),
                            Direction::Up,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    'A' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(1),
                            Direction::Up,
                            if points_of_interest == 0 {
                                1
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'B' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(1),
                            Direction::Up,
                            if points_of_interest == 1 {
                                2
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'C' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(1),
                            Direction::Up,
                            if points_of_interest == 2 {
                                3
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    _ => bail!("Unexpected segment at ({}, {})", row - 1, col),
                }
            }

            if col + 1 < map.cols && direction != Direction::Left {
                match map.segments[row][col + 1] {
                    '#' => {}
                    '.' | 'S' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(1),
                            Direction::Right,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '+' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_add(1),
                            Direction::Right,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(2),
                            Direction::Right,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    'A' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(1),
                            Direction::Right,
                            if points_of_interest == 0 {
                                1
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'B' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(1),
                            Direction::Right,
                            if points_of_interest == 1 {
                                2
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'C' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(1),
                            Direction::Right,
                            if points_of_interest == 2 {
                                3
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    _ => bail!("Unexpected segment at ({}, {})", row, col + 1),
                }
            }

            if row + 1 < map.rows && direction != Direction::Up {
                match map.segments[row + 1][col] {
                    '#' => {}
                    '.' | 'S' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(1),
                            Direction::Down,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '+' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_add(1),
                            Direction::Down,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(2),
                            Direction::Down,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    'A' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(1),
                            Direction::Down,
                            if points_of_interest == 0 {
                                1
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'B' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(1),
                            Direction::Down,
                            if points_of_interest == 1 {
                                2
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'C' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(1),
                            Direction::Down,
                            if points_of_interest == 2 {
                                3
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    _ => bail!("Unexpected segment at ({}, {})", row + 1, col),
                }
            }

            if col > 0 && direction != Direction::Right {
                match map.segments[row][col - 1] {
                    '#' => {}
                    '.' | 'S' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(1),
                            Direction::Left,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '+' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_add(1),
                            Direction::Left,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(2),
                            Direction::Left,
                            points_of_interest,
                            distance + 1,
                        ));
                    }
                    'A' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(1),
                            Direction::Left,
                            if points_of_interest == 0 {
                                1
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'B' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(1),
                            Direction::Left,
                            if points_of_interest == 1 {
                                2
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    'C' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(1),
                            Direction::Left,
                            if points_of_interest == 2 {
                                3
                            } else {
                                points_of_interest
                            },
                            distance + 1,
                        ));
                    }
                    _ => bail!("Unexpected segment at ({}, {})", row, col - 1),
                }
            }
        }

        Err(anyhow!("Cannot find cycle"))
    }

    fn landing_distance_from_simulation(map: &Map, start_pos: Pos, start_altitude: u32) -> u32 {
        let mut max_distance = 0;

        let mut queue = VecDeque::from([(start_pos, start_altitude, Direction::Down)]);

        while let Some(((row, col), altitude, direction)) = queue.pop_front() {
            max_distance = max_distance.max(row);

            if altitude == 0 {
                continue;
            }

            if row > 0 && direction != Direction::Down {
                match map.segments[row - 1][col] {
                    '+' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_add(1),
                            Direction::Up,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(2),
                            Direction::Up,
                        ));
                    }
                    ch if ch == '.' || ch.is_ascii_uppercase() => {
                        queue.push_back((
                            (row - 1, col),
                            altitude.saturating_sub(1),
                            Direction::Up,
                        ));
                    }
                    _ => {}
                }
            }
            if col + 1 < map.cols && direction != Direction::Left {
                match map.segments[row][col + 1] {
                    '+' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_add(1),
                            Direction::Right,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(2),
                            Direction::Right,
                        ));
                    }
                    ch if ch == '.' || ch.is_ascii_uppercase() => {
                        queue.push_back((
                            (row, col + 1),
                            altitude.saturating_sub(1),
                            Direction::Right,
                        ));
                    }
                    _ => {}
                }
            }
            if row + 1 < map.rows && direction != Direction::Up {
                match map.segments[row + 1][col] {
                    '+' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_add(1),
                            Direction::Down,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(2),
                            Direction::Down,
                        ));
                    }
                    ch if ch == '.' || ch.is_ascii_uppercase() => {
                        queue.push_back((
                            (row + 1, col),
                            altitude.saturating_sub(1),
                            Direction::Down,
                        ));
                    }
                    _ => {}
                }
            }
            if col > 0 && direction != Direction::Right {
                match map.segments[row][col - 1] {
                    '+' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_add(1),
                            Direction::Left,
                        ));
                    }
                    '-' => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(2),
                            Direction::Left,
                        ));
                    }
                    ch if ch == '.' || ch.is_ascii_uppercase() => {
                        queue.push_back((
                            (row, col - 1),
                            altitude.saturating_sub(1),
                            Direction::Left,
                        ));
                    }
                    _ => {}
                }
            }
        }

        max_distance as u32
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "#....S....#
#.........#
#---------#
#.........#
#..+.+.+..#
#.+-.+.++.#
#.........#";

            assert_eq!(part_1(notes)?, 1045);

            Ok(())
        }

        #[test]
        fn example_2_a() -> Result<()> {
            let notes = "####S####
#-.+++.-#
#.+.+.+.#
#-.+.+.-#
#A+.-.+C#
#.+-.-+.#
#.+.B.+.#
#########";

            assert_eq!(part_2(notes)?, 24);

            Ok(())
        }

        #[test]
        fn example_2_b() -> Result<()> {
            let notes = "###############S###############
#+#..-.+.-++.-.+.--+.#+.#++..+#
#-+-.+-..--..-+++.+-+.#+.-+.+.#
#---.--+.--..++++++..+.-.#.-..#
#+-+.#+-.#-..+#.--.--.....-..##
#..+..-+-.-+.++..-+..+#-.--..-#
#.--.A.-#-+-.-++++....+..C-...#
#++...-..+-.+-..+#--..-.-+..-.#
#..-#-#---..+....#+#-.-.-.-+.-#
#.-+.#+++.-...+.+-.-..+-++..-.#
##-+.+--.#.++--...-+.+-#-+---.#
#.-.#+...#----...+-.++-+-.+#..#
#.---#--++#.++.+-+.#.--..-.+#+#
#+.+.+.+.#.---#+..+-..#-...---#
#-#.-+##+-#.--#-.-......-#..-##
#...+.-+..##+..+B.+.#-+-++..--#
###############################";

            assert_eq!(part_2(notes)?, 78);

            Ok(())
        }

        #[test]
        fn example_2_c() -> Result<()> {
            let notes = "###############S###############
#-----------------------------#
#-------------+++-------------#
#-------------+++-------------#
#-------------+++-------------#
#-----------------------------#
#-----------------------------#
#-----------------------------#
#--A-----------------------C--#
#-----------------------------#
#-----------------------------#
#-----------------------------#
#-----------------------------#
#-----------------------------#
#-----------------------------#
#--------------B--------------#
#-----------------------------#
#-----------------------------#
###############################";

            assert_eq!(part_2(notes)?, 206);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "#......S......#
#-...+...-...+#
#.............#
#..+...-...+..#
#.............#
#-...-...+...-#
#.............#
#..#...+...+..#";

            assert_eq!(part_3(notes)?, 768790);

            Ok(())
        }
    }
}
