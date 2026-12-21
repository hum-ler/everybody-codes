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
    use std::collections::HashMap;

    use anyhow::{Result, bail};

    pub(super) fn part_1(notes: &str) -> Result<String> {
        let mut machine = Machine::try_from(notes)?;

        machine.right_pull(100);

        Ok(machine.display())
    }

    pub(super) fn part_2(notes: &str) -> Result<usize> {
        const PULLS: usize = 202420242024;

        let mut machine = Machine::try_from(notes)?;

        let Some(machine_cycle) = find_machine_cycle(&machine) else {
            bail!("Cannot get cycle length");
        };

        let mut coins = 0;

        for _ in 0..machine_cycle {
            machine.right_pull(1);

            coins += machine.coins();
        }

        coins *= PULLS / machine_cycle;

        for _ in 0..PULLS % machine_cycle {
            machine.right_pull(1);

            coins += machine.coins();
        }

        Ok(coins)
    }

    pub(super) fn part_3(notes: &str) -> Result<String> {
        let mut machine = Machine::try_from(notes)?;

        let Some((min, max)) = minmax_left_lever(&mut machine, 256) else {
            bail!("Cannot get minimum or maximum coins");
        };

        Ok(format!("{} {}", max, min))
    }

    struct Strip<'a> {
        jump: usize,
        faces: Vec<&'a str>,
    }

    struct Machine<'a> {
        strips: Vec<Strip<'a>>,
        offset: isize,
        pulls: usize,
    }

    impl<'a> TryFrom<&'a str> for Machine<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if !value.is_ascii() {
                bail!("Input is not ASCII");
            }

            let Some((jumps, faces)) = value.split_once("\n\n") else {
                bail!("Cannot split input into jumps and faces: {}", value);
            };

            let jumps = jumps
                .split_terminator(',')
                .map(str::parse::<usize>)
                .collect::<Result<Vec<_>, _>>()?;

            let mut strips = jumps
                .into_iter()
                .map(|jump| Strip {
                    jump,
                    faces: Default::default(),
                })
                .collect::<Vec<_>>();
            if strips.is_empty() {
                bail!("Invalid input (empty jumps): {}", value);
            }

            let faces = faces.lines().collect::<Vec<_>>();
            let cols = faces.first().map_or(0, |s| s.len());
            if cols != strips.len() * 4 - 1 || !faces.iter().all(|line| line.len() == cols) {
                dbg!(strips.len());
                dbg!(cols);
                for line in &faces {
                    dbg!(line.len());
                }
                bail!("Invalid faces: {:?}", faces);
            }

            for (index, strip) in strips.iter_mut().enumerate() {
                for line in &faces {
                    let face = &line[index * 4..index * 4 + 3];

                    if face == "   " {
                        break;
                    }

                    strip.faces.push(face);
                }
            }
            if strips.iter().any(|strip| strip.faces.is_empty()) {
                bail!("Cannot get faces for every strip");
            }

            Ok(Self {
                strips,
                offset: 0,
                pulls: 0,
            })
        }
    }

    impl Machine<'_> {
        #[allow(dead_code)]
        fn left_pull(&mut self) {
            self.offset += 1;
        }

        #[allow(dead_code)]
        fn left_push(&mut self) {
            self.offset -= 1;
        }

        fn right_pull(&mut self, n: usize) {
            self.pulls += n;
        }

        fn faces(&self) -> impl Iterator<Item = &str> {
            self.strips.iter().map(|strip| {
                let offset = if self.offset.is_negative() {
                    let mut offset = self.offset;

                    while offset.is_negative() {
                        offset += strip.faces.len() as isize;
                    }

                    offset as usize
                } else {
                    self.offset as usize
                };

                strip.faces[(self.pulls * strip.jump + offset) % strip.faces.len()]
            })
        }

        fn coins(&self) -> usize {
            let mut eyes_count: HashMap<&str, usize> = Default::default();

            for face in self.faces() {
                *eyes_count.entry(&face[..1]).or_default() += 1;
                *eyes_count.entry(&face[2..]).or_default() += 1;
            }

            eyes_count
                .into_values()
                .map(|count| if count >= 3 { count - 2 } else { 0 })
                .sum()
        }

        fn display(&self) -> String {
            self.faces().collect::<Vec<_>>().join(" ")
        }
    }

    fn find_machine_cycle(machine: &Machine) -> Option<usize> {
        machine
            .strips
            .iter()
            .map(|strip| {
                // Get the pull cycle, not just the strip cycling.
                find_strip_cycle(strip) / strip.jump
            })
            .reduce(lcm)
    }

    fn find_strip_cycle(strip: &Strip) -> usize {
        lcm(strip.jump, strip.faces.len())
    }

    fn lcm(a: usize, b: usize) -> usize {
        assert!(a > 0);
        assert!(b > 0);

        (a * b) / gcd(a, b)
    }

    fn gcd(mut a: usize, mut b: usize) -> usize {
        assert!(a > 0);
        assert!(b > 0);

        while b > 0 {
            (a, b) = (b, a % b);
        }

        a
    }

    fn minmax_left_lever(machine: &mut Machine, right_pulls: usize) -> Option<(usize, usize)> {
        // We start with {pulls: 0, offset:0, coins: 0}.
        //
        // At pull p, offset ranges from -p to p.
        //
        // For a combination of (p, o, c), only previous combinations that can lead up to it are:
        // - (p - 1, o - 1, c_1)
        // - (p - 1, o    , c_2)
        // - (p - 1, o + 1, c_3).
        // We pick the minimum / maximum out of {c_1, c_2, c_3} to determine c.

        let offset_to_index = |offset: isize| -> usize {
            assert!(offset.unsigned_abs() <= right_pulls);

            if offset.is_negative() {
                right_pulls.saturating_add_signed(offset)
            } else {
                offset as usize + right_pulls
            }
        };

        fn get_contributor_indices(index: usize, cols: usize) -> impl Iterator<Item = usize> {
            assert!(index < cols);

            if index == 0 {
                vec![0, 1].into_iter()
            } else if index + 1 == cols {
                vec![cols - 2, cols - 1].into_iter()
            } else {
                vec![index - 1, index, index + 1].into_iter()
            }
        }

        let cols = right_pulls * 2 + 1;
        let mut min_table = vec![vec![None; cols]; 2]; // odd and even pulls
        let mut max_table = vec![vec![None; cols]; 2]; // odd and even pulls

        for pull in 1..=right_pulls {
            for offset in -(pull as isize)..=(pull as isize) {
                let index = offset_to_index(offset);

                let new_coins = check_coins_helper(machine, pull, offset);

                min_table[pull & 1][index] = Some(
                    new_coins
                        + get_contributor_indices(index, cols)
                            .filter_map(|index| min_table[(pull - 1) & 1][index])
                            .min()
                            .unwrap_or_default(),
                );
                max_table[pull & 1][index] = Some(
                    new_coins
                        + get_contributor_indices(index, cols)
                            .filter_map(|index| max_table[(pull - 1) & 1][index])
                            .max()
                            .unwrap_or_default(),
                );
            }
        }

        let min = min_table
            .get(right_pulls & 1)
            .and_then(|row| row.iter().flatten().min())
            .copied()?;
        let max = max_table
            .get(right_pulls & 1)
            .and_then(|row| row.iter().flatten().max())
            .copied()?;

        Some((min, max))
    }

    fn check_coins_helper(machine: &mut Machine, pulls: usize, offset: isize) -> usize {
        machine.pulls = pulls;
        machine.offset = offset;

        machine.coins()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const NOTES: &str = "1,2,3

^_^ -.- ^,-
>.- ^_^ >.<
-_- -.- >.<
    -.^ ^_^
    >.>    ";

        const NOTES_3: &str = "1,2,3

^_^ -.- ^,-
>.- ^_^ >.<
-_- -.- ^.^
    -.^ >.<
    >.>    ";

        #[test]
        fn example_1() -> Result<()> {
            assert_eq!(part_1(NOTES)?, ">.- -.- ^,-");

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            assert_eq!(part_2(NOTES)?, 280014668134);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            assert_eq!(part_3(NOTES_3)?, "627 128");

            Ok(())
        }

        #[test]
        fn test_3() -> Result<()> {
            let mut machine = Machine::try_from(NOTES_3)?;
            assert_eq!(machine.display(), "^_^ -.- ^,-");

            machine.right_pull(1);
            assert_eq!(machine.display(), ">.- -.- >.<");
            assert_eq!(machine.coins(), 1);

            let mut machine = Machine::try_from(NOTES_3)?;
            assert_eq!(machine.display(), "^_^ -.- ^,-");

            machine.left_pull();
            assert_eq!(machine.display(), ">.- ^_^ >.<");

            machine.right_pull(1);
            assert_eq!(machine.display(), "-_- -.^ ^,-");
            assert_eq!(machine.coins(), 2);

            let mut machine = Machine::try_from(NOTES_3)?;
            assert_eq!(machine.display(), "^_^ -.- ^,-");

            machine.left_push();
            assert_eq!(machine.display(), "-_- >.> >.<");

            machine.right_pull(1);
            assert_eq!(machine.display(), "^_^ ^_^ ^.^");
            assert_eq!(machine.coins(), 4);

            Ok(())
        }
    }
}
