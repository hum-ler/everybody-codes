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

    use anyhow::{Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<usize> {
        let (words, inscription) = parse_notes_into_words_and_inscription(notes)?;

        Ok(words
            .iter()
            .map(|&word| inscription.matches(word).count())
            .sum())
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        if !notes.is_ascii() {
            bail!("Input is not ASCII");
        }

        let (words, inscription) = parse_notes_into_words_and_inscription(notes)?;

        let words = words
            .into_iter()
            .map(|word| word.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let inscription = inscription
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        Ok(inscription
            .iter()
            .map(|haystack| {
                words
                    .iter()
                    .fold(HashSet::new(), |acc, pat| {
                        &acc | &matches_with_rev(pat, haystack, false)
                    })
                    .len()
            })
            .sum())
    }

    pub(super) fn part_3(notes: &str) -> Result<usize> {
        let (words, inscription) = parse_notes_into_words_and_inscription(notes)?;

        let words = words
            .into_iter()
            .map(|word| word.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let inscription = inscription
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let cols = inscription.first().map_or(0, Vec::len);

        if cols == 0 || !inscription.iter().all(|row| row.len() == cols) {
            bail!("Input is not rectangular");
        }

        let mut scales = HashSet::new(); // {(row, col)}

        for (row, haystack) in inscription.iter().enumerate() {
            for pat in &words {
                for col in matches_with_rev(pat, haystack, true) {
                    scales.insert((row, col));
                }
            }
        }

        for col in 0..cols {
            let haystack = inscription.iter().map(|row| row[col]).collect::<Vec<_>>();

            for pat in &words {
                for row in matches_with_rev(pat, &haystack, false) {
                    scales.insert((row, col));
                }
            }
        }

        Ok(scales.len())
    }

    fn parse_notes_into_words_and_inscription(notes: &str) -> Result<(Vec<&str>, &str)> {
        let Some((words, inscription)) = notes.split_once("\n\n") else {
            bail!("Cannot split input into words and inscription: {}", notes);
        };

        let Some(words) = words
            .strip_prefix("WORDS:")
            .map(|s| s.split_terminator(',').collect::<Vec<_>>())
        else {
            bail!("Cannot extract words from input: {}", words);
        };

        Ok((words, inscription))
    }

    /// Search for all matches of `pat` as well as the reverse of `pat` inside `haystack`.
    ///
    /// Overlapping matches are allowed.
    ///
    /// Set `allow_wraparound` to true if matches can extend beyond the end of `haystack` and wrap
    /// back to the front.
    ///
    /// Returns the indices into `haystack` that are matched.
    fn matches_with_rev(pat: &[char], haystack: &[char], allow_wraparound: bool) -> HashSet<usize> {
        let mut indices = HashSet::new();

        if pat.is_empty() || pat.len() > haystack.len() {
            return indices;
        }

        let mut rev = pat.to_owned();
        rev.reverse();

        let mut ext_haystack = haystack.to_owned();

        if allow_wraparound {
            ext_haystack.extend_from_slice(&haystack[..pat.len() - 1]);
        }

        for start in 0..haystack.len() {
            if ext_haystack[start..].starts_with(pat) || ext_haystack[start..].starts_with(&rev) {
                for index in start..start + pat.len() {
                    indices.insert(index % haystack.len());
                }
            }
        }

        indices
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,HER

AWAKEN THE POWER ADORNED WITH THE FLAMES BRIGHT IRE";

            assert_eq!(part_1(notes)?, 4);

            Ok(())
        }

        #[test]
        fn example_1_b() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,HER

THE FLAME SHIELDED THE HEART OF THE KINGS";

            assert_eq!(part_1(notes)?, 3);

            Ok(())
        }

        #[test]
        fn example_1_c() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,HER

POWE PO WER P OWE R";

            assert_eq!(part_1(notes)?, 2);

            Ok(())
        }

        #[test]
        fn example_1_d() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,HER

THERE IS THE END";

            assert_eq!(part_1(notes)?, 3);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,HER,QAQ

AWAKEN THE POWE ADORNED WITH THE FLAMES BRIGHT IRE
THE FLAME SHIELDED THE HEART OF THE KINGS
POWE PO WER P OWE R
THERE IS THE END
QAQAQ";

            assert_eq!(part_2(notes)?, 42);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "WORDS:THE,OWE,MES,ROD,RODEO

HELWORLT
ENIGWDXL
TRODEOAL";

            assert_eq!(part_3(notes)?, 10);

            Ok(())
        }
    }
}
