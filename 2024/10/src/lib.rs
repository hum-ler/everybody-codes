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
    use std::collections::HashSet;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(notes: &str) -> Result<String> {
        let lines = notes.lines().collect::<Vec<_>>();

        let grid = parse_lines_into_grid(&lines)?;

        Ok(get_runic_word(&grid)?.into_iter().collect())
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        let grids = parse_notes_into_grids(notes)?;

        grids
            .into_iter()
            .map(|grid| get_runic_word(&grid).and_then(|runic_word| power(&runic_word)))
            .sum()
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        let mut wall = notes
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        if wall.len() < 14 || wall.len() % 12 != 2 {
            bail!("Unexpected wall height: {}", wall.len());
        }

        let cols = wall.first().map_or(0, Vec::len);
        if cols < 14 || cols % 12 != 2 || !wall.iter().all(|row| row.len() == cols) {
            bail!("Unexpected wall width");
        }

        solve_runic_words(&mut wall)?;

        extract_runic_words(&wall)
            .map(|runic_word| power(&runic_word))
            .sum()
    }

    type Grid = [[char; 8]; 8];
    type RunicWord = [char; 16];

    fn parse_lines_into_grid(lines: &[&str]) -> Result<Grid> {
        let grid = lines
            .iter()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        if grid.len() != 8 || !grid.iter().all(|row| row.len() == 8) {
            bail!("Not 8x8 input: {:?}", lines);
        }

        let grid = grid
            .into_iter()
            .map(|row| {
                row.try_into()
                    .map_err(|v: Vec<_>| anyhow!("Cannot map Vec to array: {:?}", v))
            })
            .collect::<Result<Vec<_>>>()?;

        grid.try_into()
            .map_err(|v: Vec<_>| anyhow!("Cannot map Vec to array: {:?}", v))
    }

    fn get_runic_word(grid: &Grid) -> Result<RunicWord> {
        (0..16)
            .map(|index| {
                let (row, col) = (index / 4 + 2, index % 4 + 2);

                for ch in [grid[0][col], grid[1][col], grid[6][col], grid[7][col]] {
                    if [grid[row][0], grid[row][1], grid[row][6], grid[row][7]].contains(&ch) {
                        return Ok(ch);
                    }
                }

                Err(anyhow!("Cannot find repeated char"))
            })
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|v: Vec<_>| anyhow!("Cannot convert Vec to array: {:?}", v))
    }

    fn parse_notes_into_grids(notes: &str) -> Result<Vec<Grid>> {
        fn parse_segment_into_grids(s: &str) -> Result<Vec<Grid>> {
            let lines = s.lines().collect::<Vec<_>>();
            if !lines.len() == 8 {
                bail!("Invalid input: {:?}", lines);
            }

            let grids = lines
                .into_iter()
                .map(|line| line.split_whitespace().collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let cols = grids.first().map_or(0, Vec::len);
            if cols == 0
                || !grids
                    .iter()
                    .all(|row| row.len() == cols && row.iter().all(|line| line.len() == 8))
            {
                bail!("Input is not rectangular");
            }

            (0..cols)
                .map(|col| {
                    let lines = grids.iter().map(|row| row[col]).collect::<Vec<_>>();

                    parse_lines_into_grid(&lines)
                })
                .collect()
        }

        if !notes.is_ascii() {
            bail!("Input is not ASCII");
        }

        Ok(notes
            .split_terminator("\n\n")
            .map(parse_segment_into_grids)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect())
    }

    fn power(runic_word: &RunicWord) -> Result<u32> {
        if runic_word.len() != 16 {
            bail!("Invalid runic word: {:?}", runic_word);
        }

        runic_word
            .iter()
            .enumerate()
            .try_fold(0, |acc, (index, ch)| {
                if !ch.is_ascii_uppercase() {
                    bail!("Not ASCII uppercase: {}", ch);
                }

                let base = (*ch as u8 - b'A' + 1) as u32;
                let pos = (index + 1) as u32;

                Ok(acc + base * pos)
            })
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// Gets the top-left [Pos]s of all [RunicWord]s in a platinum block `wall`.
    fn platinum_block_offsets(wall: &[Vec<char>]) -> Vec<Pos> {
        let rows = wall.len();
        let cols = wall.first().map_or(0, Vec::len);

        (0..rows / 6)
            .flat_map(move |row| (0..cols / 6).map(move |col| (2 + row * 6, 2 + col * 6)))
            .collect()
    }

    /// Fills in the given platinum block `wall` as much as possible.
    ///
    /// Note that not every filled-in [RunicWord] (while algorithmically correct) is valid because
    /// it can contain repeated characters.
    fn solve_runic_words(wall: &mut [Vec<char>]) -> Result<()> {
        /// Solves the character at the given position using the normal "repeated in row and column"
        /// rules.
        ///
        /// Returns the number of characters updated in `wall`.
        fn normal_solve(
            row: usize,
            row_offset: usize,
            col: usize,
            col_offset: usize,
            wall: &mut [Vec<char>],
        ) -> usize {
            if wall[row + row_offset][col + col_offset].is_ascii_uppercase() {
                return 0;
            }

            for ch in [
                wall[row - 2][col + col_offset],
                wall[row - 1][col + col_offset],
                wall[row + 4][col + col_offset],
                wall[row + 5][col + col_offset],
            ] {
                if ch != '?'
                    && [
                        wall[row + row_offset][col - 2],
                        wall[row + row_offset][col - 1],
                        wall[row + row_offset][col + 4],
                        wall[row + row_offset][col + 5],
                    ]
                    .contains(&ch)
                {
                    wall[row + row_offset][col + col_offset] = ch;

                    return 1;
                }
            }

            0
        }

        /// Tests whether any '.' or '?' character on `test_set` can be replaced with an actual
        /// value from `ref_set`.
        ///
        /// Returns (value_from_ref_set, index_into_test_set) if a replacement is possible.
        fn infer(ref_set: [char; 4], test_set: [char; 4]) -> Option<(char, usize)> {
            if !ref_set.iter().all(char::is_ascii_uppercase) {
                return None;
            }

            if test_set.iter().filter(|ch| ch.is_ascii_uppercase()).count() != 3 {
                return None;
            }

            if let Some(pos) = test_set.iter().position(|ch| *ch == '.' || *ch == '?') {
                for ch in ref_set {
                    if !test_set.contains(&ch) {
                        return Some((ch, pos));
                    }
                }
            }

            None
        }

        /// Solves a '.' or '?' character at the given row using inference.
        ///
        /// Returns the number of characters updated in `wall`.
        fn inference_solve_row(row: usize, col: usize, wall: &mut [Vec<char>]) -> usize {
            let outer_row = [
                wall[row][col - 2],
                wall[row][col - 1],
                wall[row][col + 4],
                wall[row][col + 5],
            ];
            let inner_row = [
                wall[row][col],
                wall[row][col + 1],
                wall[row][col + 2],
                wall[row][col + 3],
            ];

            // Fill a '.'.
            if let Some((ch, index)) = infer(outer_row, inner_row) {
                wall[row][col + index] = ch;

                return 1;
            }

            // Fill a '?'.
            if let Some((ch, index)) = infer(inner_row, outer_row) {
                match index {
                    0 => wall[row][col - 2] = ch,
                    1 => wall[row][col - 1] = ch,
                    2 => wall[row][col + 4] = ch,
                    3 => wall[row][col + 5] = ch,
                    _ => unreachable!(),
                }

                return 1;
            }

            0
        }

        /// Solves a '.' or '?' character at the given column using inference.
        ///
        /// Returns the number of characters updated in `wall`.
        fn inference_solve_col(row: usize, col: usize, wall: &mut [Vec<char>]) -> usize {
            let outer_col = [
                wall[row - 2][col],
                wall[row - 1][col],
                wall[row + 4][col],
                wall[row + 5][col],
            ];
            let inner_col = [
                wall[row][col],
                wall[row + 1][col],
                wall[row + 2][col],
                wall[row + 3][col],
            ];

            // Fill a '.'.
            if let Some((ch, offset)) = infer(outer_col, inner_col) {
                wall[row + offset][col] = ch;

                return 1;
            }

            // Fill a '?'.
            if let Some((ch, index)) = infer(inner_col, outer_col) {
                match index {
                    0 => wall[row - 2][col] = ch,
                    1 => wall[row - 1][col] = ch,
                    2 => wall[row + 4][col] = ch,
                    3 => wall[row + 5][col] = ch,
                    _ => unreachable!(),
                }

                return 1;
            }

            0
        }

        let mut checksum = wall
            .iter()
            .map(|row| row.iter().filter(|ch| ch.is_ascii_uppercase()).count())
            .sum::<usize>();

        loop {
            let snapshot = checksum;

            for (row, col) in platinum_block_offsets(wall) {
                for row_offset in 0..4 {
                    for col_offset in 0..4 {
                        checksum += normal_solve(row, row_offset, col, col_offset, wall);
                    }
                }

                for row_offset in 0..4 {
                    checksum += inference_solve_row(row + row_offset, col, wall);
                }

                for col_offset in 0..4 {
                    checksum += inference_solve_col(row, col + col_offset, wall);
                }
            }

            if checksum == snapshot {
                break;
            }
        }

        Ok(())
    }

    /// Extracts the [RunicWord]s from a platinum block wall.
    fn extract_runic_words(wall: &[Vec<char>]) -> impl Iterator<Item = RunicWord> {
        platinum_block_offsets(wall)
            .into_iter()
            .filter_map(|(row, col)| {
                let runic_word = [
                    wall[row][col],
                    wall[row][col + 1],
                    wall[row][col + 2],
                    wall[row][col + 3],
                    wall[row + 1][col],
                    wall[row + 1][col + 1],
                    wall[row + 1][col + 2],
                    wall[row + 1][col + 3],
                    wall[row + 2][col],
                    wall[row + 2][col + 1],
                    wall[row + 2][col + 2],
                    wall[row + 2][col + 3],
                    wall[row + 3][col],
                    wall[row + 3][col + 1],
                    wall[row + 3][col + 2],
                    wall[row + 3][col + 3],
                ];

                // All "set" + all unique.
                (runic_word.iter().all(char::is_ascii_uppercase)
                    && runic_word
                        .iter()
                        .try_fold(HashSet::new(), |mut acc, ch| acc.insert(ch).then_some(acc))
                        .is_some())
                .then_some(runic_word)
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "**PCBS**
**RLNW**
BV....PT
CR....HZ
FL....JW
SG....MN
**FTZV**
**GMJH**";

            assert_eq!(part_1(notes)?, "PTBVRCZHFLJWGMNS");

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let runic_word = "PTBVRCZHFLJWGMNS"
                .chars()
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|v: Vec<_>| anyhow!("Cannot convert Vec to array: {:?}", v))?;

            assert_eq!(power(&runic_word)?, 1851);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "**XFZB**DCST**
**LWQK**GQJH**
?G....WL....DQ
BS....H?....CN
P?....KJ....TV
NM....Z?....SG
**NSHM**VKWZ**
**PJGV**XFNL**
WQ....?L....YS
FX....DJ....HV
?Y....WM....?J
TJ....YK....LP
**XRTK**BMSP**
**DWZN**GCJV**";

            assert_eq!(part_3(notes)?, 3889);

            Ok(())
        }
    }
}
