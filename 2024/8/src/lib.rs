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
    use anyhow::Result;

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let min_blocks = notes.parse::<u32>()?;

        let (layers, blocks) = fitting_pyramid_shrine(min_blocks);

        Ok((2 * layers).saturating_sub(1) * (blocks - min_blocks))
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        generate_recursive_thickness_shrine(notes, 1111, 20240000)
    }

    pub(super) fn part_3(notes: &str) -> Result<u64> {
        generate_worshipper_shrine(notes, 10, 202400000)
    }

    /// Finds the pyramid shrine with blocks that fits the given `min_blocks`.
    ///
    /// Returns (layers, blocks) where blocks >= `min_blocks`.
    fn fitting_pyramid_shrine(min_blocks: u32) -> (u32, u32) {
        // blocks(0)                         =  0
        // blocks(1) = 2 * 1 - 1 + blocks(0) =  1
        // blocks(2) = 2 * 2 - 1 + blocks(1) =  4
        // blocks(3) = 2 * 3 - 1 + blocks(2) =  9
        // blocks(4) = 2 * 4 - 1 + blocks(3) = 16

        let mut layers = 0;
        let mut blocks = 0;

        while blocks < min_blocks {
            layers += 1;
            blocks += 2 * layers - 1;
        }

        (layers, blocks)
    }

    fn generate_recursive_thickness_shrine(
        notes: &str,
        modulus: u32,
        min_blocks: u32,
    ) -> Result<u32> {
        let factor = notes.parse::<u32>()?;

        let (layers, blocks) = fitting_recursive_thickness_shrine(factor, modulus, min_blocks);

        Ok((2 * layers).saturating_sub(1) * (blocks - min_blocks))
    }

    /// Finds the recursive thickness shrine with blocks that fits the given `min_blocks`.
    ///
    /// Returns (layers, blocks) where blocks >= `min_blocks`.
    fn fitting_recursive_thickness_shrine(
        factor: u32,
        modulus: u32,
        min_blocks: u32,
    ) -> (u32, u32) {
        // thickness(1) = 1
        // thickness(n) = thickness(n - 1) * factor % modulus
        //
        // blocks(1) = 1
        // blocks(n) = (2 * n - 1) * thickness(n) + blocks(n - 1)

        let mut layers = 1;
        let mut blocks = 1;
        let mut thickness = 1;

        while blocks < min_blocks {
            layers += 1;
            thickness = (thickness * factor) % modulus;
            blocks += (2 * layers - 1) * thickness;
        }

        (layers, blocks)
    }

    fn generate_worshipper_shrine(notes: &str, modulus: u64, min_blocks: u64) -> Result<u64> {
        let factor = notes.parse::<u64>()?;

        let blocks = fitting_worshipper_shrine(factor, modulus, min_blocks);

        Ok(blocks - min_blocks)
    }

    /// Finds the worshipper shrine with blocks that fits the given `min_blocks`.
    ///
    /// Returns blocks where blocks >= `min_blocks`.
    fn fitting_worshipper_shrine(factor: u64, modulus: u64, min_blocks: u64) -> u64 {
        // thickness(1) = 1
        // thickness(n) = thickness(n - 1) * factor % modulus + modulus
        //
        // column_height(1, 0) = 1
        // column_height(n, c) = 0 if c < -n + 1, c > n - 1
        // column_height(n, c) = column_height(n - 1, c) + thickness(n)
        //
        // column_removal(1, 0) = 0
        // column_removal(n, c) = 0 if c <= -n + 1, c >= n - 1
        // column_removal(n, c) = (2n - 1) * factor * column_height(n, c) % modulus
        //
        // blocks(n) = Sum(c = -n + 1->n - 1)(column_height(n, c) - column_removal(n, c))

        let mut layers = 1;
        let mut thickness = 1;
        let mut basis_blocks = 1;
        let mut column_heights = vec![1];
        let mut blocks = 1;

        while blocks < min_blocks {
            layers += 1;
            thickness = (thickness * factor) % modulus + modulus;
            basis_blocks += (2 * layers - 1) * thickness;

            column_heights.push(0);
            column_heights
                .iter_mut()
                .for_each(|height| *height += thickness);

            // Column 0
            let mut removed = ((2 * layers - 1) * factor * column_heights[0]) % modulus;

            // 2 * columns 1..n - 1
            removed += column_heights
                .iter()
                .take(layers as usize - 1)
                .skip(1)
                .map(|height| 2 * (((2 * layers - 1) * factor * height) % modulus))
                .sum::<u64>();

            blocks = basis_blocks - removed;
        }

        blocks
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            assert_eq!(part_1("13")?, 21);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            assert_eq!(generate_recursive_thickness_shrine("3", 5, 50)?, 27);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            assert_eq!(generate_worshipper_shrine("2", 5, 160)?, 2);

            Ok(())
        }
    }
}
