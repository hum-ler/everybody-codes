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
    use std::collections::{HashMap, HashSet};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<usize> {
        let mut cols = parse_notes_into_cols(notes)?;

        for index in 0..10 {
            cols = round(cols, index % 4)?;
        }

        shout_num(&cols).context("Cannot get shout number")
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        let mut cols = parse_notes_into_cols(notes)?;

        // {shout_num => count}
        let mut shout_history: HashMap<usize, usize> = Default::default();

        let mut index = 0;

        let shout_num = loop {
            cols = round(cols, index % 4)?;
            index += 1;

            let Some(shout_num) = shout_num(&cols) else {
                bail!("Cannot get shout number");
            };

            let entry = shout_history.entry(shout_num).or_default();
            *entry += 1;

            if *entry == 2024 {
                break shout_num;
            }
        };

        Ok(shout_num * index)
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        let mut cols = parse_notes_into_cols(notes)?;

        // {(shout_num, clapper_col)}
        let mut shout_history: HashSet<(usize, usize)> = Default::default();

        let mut index = 0;

        loop {
            cols = round(cols, index % 4)?;

            let Some(shout_num) = shout_num(&cols) else {
                bail!("Cannot get shout number");
            };

            if !shout_history.insert((shout_num, index % 4)) {
                break;
            }

            index += 1;
        }

        shout_history
            .into_iter()
            .map(|t| t.0)
            .max()
            .context("Cannot get highest shout number")
    }

    type Cols = [Vec<usize>; 4];

    fn parse_notes_into_cols(notes: &str) -> Result<Cols> {
        let mut cols = Cols::default();

        for line in notes.lines().rev() {
            let row = line
                .split_whitespace()
                .map(str::parse::<usize>)
                .collect::<Result<Vec<_>, _>>()?;
            if row.len() != 4 {
                bail!("Invalid row: {}", line);
            }

            for index in 0..4 {
                cols[index].push(row[index]);
            }
        }

        Ok(cols)
    }

    fn round(mut cols: Cols, clapper_col: usize) -> Result<Cols> {
        if clapper_col > 3 {
            bail!("Invalid clapper column: {}", clapper_col);
        }

        let Some(clapper) = cols[clapper_col].pop() else {
            bail!("Cannot retrieve clapper");
        };

        let absorb_col = (clapper_col + 1) % 4;
        let absorb_col_size = cols[absorb_col].len();
        let is_left = ((clapper - 1) / absorb_col_size) & 1 == 0;
        let offset = (clapper - 1) % absorb_col_size;
        let insert_index = if is_left {
            absorb_col_size - offset
        } else {
            offset
        };

        cols[absorb_col].insert(insert_index, clapper);

        Ok(cols)
    }

    fn shout_num(cols: &Cols) -> Option<usize> {
        cols.iter().try_fold(0, |acc, col| {
            col.last().map(|d| acc * 10usize.pow(d.ilog10() + 1) + d)
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const NOTES: &str = "2 3 4 5
6 7 8 9";

        #[test]
        fn example_1() -> Result<()> {
            let notes = "2 3 4 5
3 4 5 2
4 5 2 3
5 2 3 4";

            assert_eq!(part_1(notes)?, 2323);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            assert_eq!(part_2(NOTES)?, 50877075);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            assert_eq!(part_3(NOTES)?, 6584);

            Ok(())
        }
    }
}
