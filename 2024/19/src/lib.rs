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
    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<String> {
        let mut message = notes.parse::<Message<char>>()?;

        message.round()?;

        message.message().context("Cannot find message")
    }

    pub(super) fn part_2(notes: &str) -> Result<String> {
        let mut message = notes.parse::<Message<char>>()?;

        message.decrypt(100)?;

        message.message().context("Cannot find message")
    }

    pub(super) fn part_3(notes: &str) -> Result<String> {
        // Experimenting with the cycles for '>' and '<' shows that they keep cycling around to
        // mark a 16-character message. It also happens that the notes contains 16 non-zero digits.
        //
        // A cycle for the combined 16 digits is larger than 1048576000!
        //
        // We try to work out the position of each digit based on their individual cycles.

        let message = notes.parse::<Message<char>>()?;

        let mut tracking_message = TrackingMessage::try_from(&message)?;

        let mut tracking_records = tracking_message.track(1048576000)?;

        // Check TrackingRecord::final_pos validity.

        // All rows must be the same.
        let Some(row) = tracking_records
            .first()
            .and_then(|record| record.final_pos)
            .map(|t| t.0)
        else {
            bail!("Cannot find row of tracked digits");
        };
        if !tracking_records.iter().all(|record| {
            record
                .final_pos
                .is_some_and(|(final_row, _)| final_row == row)
        }) {
            bail!("Tracked digits are not on the same row");
        }

        // All columns must be part of the sequence.
        let Some(min_col) = tracking_records
            .iter()
            .filter_map(|record| record.final_pos.map(|t| t.1))
            .min()
        else {
            bail!("Cannot get minimum column for digits");
        };
        let Some(max_col) = tracking_records
            .iter()
            .filter_map(|record| record.final_pos.map(|t| t.1))
            .max()
        else {
            bail!("Cannot get maximum column for digits");
        };
        if max_col - min_col + 1 != tracking_records.len()
            || !(min_col..=max_col).all(|col| {
                tracking_records.iter().any(|record| {
                    record
                        .final_pos
                        .is_some_and(|(_, final_col)| final_col == col)
                })
            })
        {
            bail!("Digits are not in sequence");
        }

        tracking_records.sort_unstable_by_key(|record| record.final_pos);

        Ok(tracking_records
            .into_iter()
            .map(|record| record.orig_value)
            .collect())
    }

    #[derive(Clone, Copy)]
    enum Rotation {
        Right,
        Left,
    }

    impl TryFrom<char> for Rotation {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                'R' => Ok(Self::Right),
                'L' => Ok(Self::Left),
                _ => Err(anyhow!("Invalid rotation: {}", value)),
            }
        }
    }

    #[derive(Clone)]
    struct Message<T: Copy> {
        grid: Vec<Vec<T>>,
        rows: usize,
        cols: usize,
        rotations: Vec<Rotation>,
    }

    impl std::str::FromStr for Message<char> {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((rotations, grid)) = s.split_once("\n\n") else {
                bail!("Cannot split input into rotations and grid: {}", s);
            };

            let rotations = rotations
                .chars()
                .map(Rotation::try_from)
                .collect::<Result<Vec<_>>>()?;

            let grid = grid
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let rows = grid.len();
            if rows == 0 {
                bail!("Input is empty");
            }

            let cols = grid.first().map_or(0, Vec::len);
            if cols == 0 || !grid.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            Ok(Self {
                grid,
                rows,
                cols,
                rotations,
            })
        }
    }

    impl<T: Copy> Message<T> {
        fn decrypt(&mut self, rounds: u32) -> Result<()> {
            for _ in 0..rounds {
                self.round()?;
            }

            Ok(())
        }

        fn round(&mut self) -> Result<()> {
            self.rotation_points()
                .into_iter()
                .zip(self.rotations.clone().into_iter().cycle())
                .try_for_each(|(rotation_point, rotation)| self.rotate(&rotation, &rotation_point))
        }

        fn rotation_points(&self) -> Vec<Pos> {
            (1..self.rows - 1)
                .flat_map(|row| (1..self.cols - 1).map(move |col| (row, col)))
                .collect()
        }

        fn rotate(&mut self, rotation: &Rotation, rotation_point: &Pos) -> Result<()> {
            let (row, col) = *rotation_point;

            if !(1..self.rows - 1).contains(&row) || !(1..self.cols - 1).contains(&col) {
                bail!("Invalid rotation point: {:?}", rotation_point);
            }

            match rotation {
                Rotation::Right => {
                    (
                        self.grid[row - 1][col],
                        self.grid[row - 1][col + 1],
                        self.grid[row][col + 1],
                        self.grid[row + 1][col + 1],
                        self.grid[row + 1][col],
                        self.grid[row + 1][col - 1],
                        self.grid[row][col - 1],
                        self.grid[row - 1][col - 1],
                    ) = (
                        self.grid[row - 1][col - 1],
                        self.grid[row - 1][col],
                        self.grid[row - 1][col + 1],
                        self.grid[row][col + 1],
                        self.grid[row + 1][col + 1],
                        self.grid[row + 1][col],
                        self.grid[row + 1][col - 1],
                        self.grid[row][col - 1],
                    )
                }
                Rotation::Left => {
                    (
                        self.grid[row - 1][col],
                        self.grid[row - 1][col + 1],
                        self.grid[row][col + 1],
                        self.grid[row + 1][col + 1],
                        self.grid[row + 1][col],
                        self.grid[row + 1][col - 1],
                        self.grid[row][col - 1],
                        self.grid[row - 1][col - 1],
                    ) = (
                        self.grid[row - 1][col + 1],
                        self.grid[row][col + 1],
                        self.grid[row + 1][col + 1],
                        self.grid[row + 1][col],
                        self.grid[row + 1][col - 1],
                        self.grid[row][col - 1],
                        self.grid[row - 1][col - 1],
                        self.grid[row - 1][col],
                    )
                }
            }

            Ok(())
        }
    }

    impl Message<char> {
        fn message(&self) -> Option<String> {
            let start = self.grid.iter().enumerate().find_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .find_map(|(col, ch)| (*ch == '>').then_some((row, col)))
            })?;
            let end = self.grid.iter().enumerate().find_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .find_map(|(col, ch)| (*ch == '<').then_some((row, col)))
            })?;

            if start.0 != end.0 || start.1 >= end.1 {
                return None;
            }

            Some(self.grid[start.0][start.1 + 1..end.1].iter().collect())
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// Wraps elements that are meant to be tracked. The element should be uniquely identifiable for
    /// this purpose.
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Tracked<T>
    where
        T: Copy + Eq,
    {
        /// A tracked element.
        Tracked(T),

        /// Untracked char.
        Untracked,
    }

    /// A record for tracking the movement of characters in a [Message].
    #[derive(Clone, Copy)]
    struct TrackingRecord<T>
    where
        T: Copy + Eq,
    {
        /// The original element in the [Message].
        orig_value: T,

        /// The original [Pos] of [Self::orig_value] inside the [Message::grid].
        orig_pos: Pos,

        /// The remaining rounds to move after the cycle is discovered.
        remaining_rounds: Option<usize>,

        /// The final [Pos] of [Self::orig_value] after [Self::remaining_rounds] is depleted.
        final_pos: Option<Pos>,
    }

    /// Tracks the digit characters in a [Message].
    struct TrackingMessage {
        message: Message<Tracked<usize>>,
        records: Vec<TrackingRecord<char>>,
        map: Vec<Vec<Pos>>,
    }

    impl TryFrom<&Message<char>> for TrackingMessage {
        type Error = anyhow::Error;

        fn try_from(value: &Message<char>) -> std::result::Result<Self, Self::Error> {
            let mut records = Vec::new();
            let mut record_index = 0usize;

            let grid = value
                .grid
                .iter()
                .enumerate()
                .map(|(row, chars)| {
                    chars
                        .iter()
                        .enumerate()
                        .map(|(col, ch)| {
                            if ch.is_ascii_digit() && *ch != '0' {
                                let output = Tracked::Tracked(record_index);
                                record_index += 1;

                                records.push(TrackingRecord {
                                    orig_value: *ch,
                                    orig_pos: (row, col),
                                    remaining_rounds: None,
                                    final_pos: None,
                                });

                                output
                            } else {
                                Tracked::Untracked
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            Ok(Self {
                message: Message {
                    grid,
                    rows: value.rows,
                    cols: value.cols,
                    rotations: value.rotations.clone(),
                },
                records,
                map: Self::generate_map(value)?,
            })
        }
    }

    impl TrackingMessage {
        /// Creates a mapping of before and after [Pos]s after performing one iteration of
        /// [Message::round].
        fn generate_map(message: &Message<char>) -> Result<Vec<Vec<Pos>>> {
            let grid = (0..message.rows)
                .map(|row| (0..message.cols).map(|col| (row, col)).collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let mut sample_message = Message {
                grid,
                rows: message.rows,
                cols: message.cols,
                rotations: message.rotations.clone(),
            };

            sample_message.round()?;

            Ok(sample_message.grid)
        }

        /// Executes an iteration of [Message::round].
        fn round(&mut self) {
            let next_grid = self
                .map
                .iter()
                .map(|positions| {
                    positions
                        .iter()
                        .map(|(row, col)| self.message.grid[*row][*col])
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            self.message.grid = next_grid;
        }

        /// Checks whether every tracked digit character in [Self::records] have its
        /// [TrackingRecord::final_pos]s resolved.
        fn tracking_completed(&self) -> bool {
            self.records
                .iter()
                .all(|tracking_record| tracking_record.final_pos.is_some())
        }

        /// Updates [Self::records] after performing [Self::round].
        fn update_records(&mut self, rounds: usize, total_rounds: usize) {
            for (index, record) in self.records.iter_mut().enumerate() {
                if record.final_pos.is_some() {
                    continue;
                }

                if let Some(ref mut rounds) = record.remaining_rounds {
                    *rounds -= 1;

                    if *rounds == 0 {
                        record.final_pos =
                            self.message
                                .grid
                                .iter()
                                .enumerate()
                                .find_map(|(row, trackeds)| {
                                    trackeds.iter().enumerate().find_map(|(col, tracked)| {
                                        (*tracked == Tracked::Tracked(index)).then_some((row, col))
                                    })
                                });
                    }

                    continue;
                }

                if self.message.grid[record.orig_pos.0][record.orig_pos.1]
                    == Tracked::Tracked(index)
                {
                    record.remaining_rounds = Some(total_rounds % rounds);

                    if record.remaining_rounds == Some(0) {
                        record.final_pos = Some(record.orig_pos);
                    }
                }
            }
        }

        /// Tracks the digit characters in [Self::message] in order to locate them after running
        /// `total_rounds` rounds.
        ///
        /// Returns a copy of [Self::records]. Caller must check the records for correctness.
        fn track(&mut self, total_rounds: usize) -> Result<Vec<TrackingRecord<char>>> {
            let mut rounds = 0;

            while !self.tracking_completed() {
                self.round();
                rounds += 1;

                self.update_records(rounds, total_rounds);
            }

            Ok(self.records.clone())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "LR

>-IN-
-----
W---<";

            assert_eq!(part_1(notes)?, "WIN");

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "RRLL

A.VI..>...T
.CC...<...O
.....EIB.R.
.DHB...YF..
.....F..G..
D.H........";

            assert_eq!(part_2(notes)?, "VICTORY");

            Ok(())
        }
    }
}
