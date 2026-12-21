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

mod a_star_search;
mod held_karp_search;

mod solution {
    use std::collections::{HashMap, VecDeque};

    use anyhow::{Context, Result, bail};

    use crate::a_star_search::a_star_search;
    // use crate::held_karp_search::held_karp_search;

    pub(super) fn part_1(notes: &str) -> Result<u32> {
        let grid = parse_notes_into_grid(notes)?;

        let Some(entrance) = grid.first().and_then(|row| {
            row.iter()
                .enumerate()
                .find_map(|(col, ch)| (*ch == '.').then_some((0, col)))
        }) else {
            bail!("Cannot find position of entrance");
        };

        let distances_from_entrance = bfs_distances(entrance, &grid);

        let herb_positions = grid
            .iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, ch)| (*ch == 'H').then_some((row, col)))
            })
            .collect::<Vec<_>>();

        let Some(herb_distances) = herb_positions
            .into_iter()
            .map(|(row, col)| distances_from_entrance[row][col])
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot find all shortest paths");
        };

        herb_distances
            .into_iter()
            .min()
            .map(|d| d * 2)
            .context("Cannot find shortest path")
    }

    pub(super) fn part_2(notes: &str) -> Result<u32> {
        let grid = parse_notes_into_grid(notes)?;

        let Some(entrance) = grid.first().and_then(|row| {
            row.iter()
                .enumerate()
                .find_map(|(col, ch)| (*ch == '.').then_some((0, col)))
        }) else {
            bail!("Cannot find position of entrance");
        };

        cluster_shortest_distance(grid, entrance)
    }

    pub(super) fn part_3(notes: &str) -> Result<u32> {
        part_2(notes)
    }

    fn parse_notes_into_grid(notes: &str) -> Result<Vec<Vec<char>>> {
        if !notes.is_ascii() {
            bail!("Input is not ASCII");
        }

        let grid = notes
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let cols = grid.first().map_or(0, Vec::len);
        if cols == 0 || !grid.iter().all(|row| row.len() == cols) {
            bail!("Input is not rectangular");
        }

        Ok(grid)
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn bfs_distances(from: Pos, grid: &[Vec<char>]) -> Vec<Vec<Option<u32>>> {
        let mut distances = vec![vec![None; grid.first().map_or(0, Vec::len)]; grid.len()];

        let mut queue = VecDeque::from([(from, 0)]);

        while let Some(((row, col), distance)) = queue.pop_front() {
            if distances[row][col].is_some() {
                continue;
            }

            distances[row][col] = Some(distance);

            if row > 0 && !matches!(grid[row - 1][col], '#' | '~') {
                queue.push_back(((row - 1, col), distance + 1));
            }

            [(row, col + 1), (row + 1, col), (row, col - 1)]
                .into_iter()
                .for_each(|(row, col)| {
                    if !matches!(grid[row][col], '#' | '~') {
                        queue.push_back(((row, col), distance + 1));
                    }
                });
        }

        distances
    }

    /// Finds the shortest distance for travelling from a starting [Pos], visit exactly one vertex
    /// per cluster, and then return to the starting [Pos].
    ///
    /// This is a [Generalised Travelling Salesman
    /// Problem](https://www.sciencedirect.com/science/article/pii/S0377221723005581).
    fn cluster_shortest_distance(grid: Vec<Vec<char>>, start_pos: Pos) -> Result<u32> {
        // Group points of interest into clusters, setting the starting position as a single vertex
        // in its own cluster.
        let mut vertex_indices = vec![vec![0]]; // indices into vertex_positions, grouped by cluster
        let mut vertex_positions = vec![start_pos];

        let mut clusters: HashMap<char, Vec<_>> = Default::default();
        let mut vertex_index = 1; // 0 is used by start_pos

        grid.iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars.iter().enumerate().filter_map(move |(col, ch)| {
                    (!matches!(ch, '#' | '~' | '.')).then_some((*ch, (row, col)))
                })
            })
            .for_each(|(ch, pos)| clusters.entry(ch).or_default().push(pos));

        for positions in clusters.into_values() {
            let mut cluster_indices = Vec::new();

            for pos in positions {
                vertex_positions.push(pos);
                cluster_indices.push(vertex_index);
                vertex_index += 1;
            }

            vertex_indices.push(cluster_indices);
        }

        // Create a table of distances from vertex to vertex.
        //
        // From here, the distances from a vertex to another cluster is:
        // ```
        // let from_cluster = 1;
        // let from_vertex = 1;
        // let from_index = vertex_indices[from_cluster][from_vertex];
        //
        // let to_cluster = 2;
        // let to_cluster_start = vertex_indices[to_cluster][0];
        // let size = vertex_indices[to_cluster].len();
        //
        // let distances = &vertex_distances[from_index][to_cluster_start..to_cluster_start + size];
        // ```
        let mut vertex_distances = vec![vec![0; vertex_positions.len()]; vertex_positions.len()];

        for &from_index in vertex_indices.iter().flatten() {
            let distances = bfs_distances(vertex_positions[from_index], &grid);

            for &to_index in vertex_indices.iter().flatten() {
                let (row, col) = vertex_positions[to_index];
                let Some(distance) = distances[row][col] else {
                    bail!(
                        "Cannot locate distance from {:?} to {:?}",
                        vertex_positions[from_index],
                        vertex_positions[to_index]
                    );
                };

                vertex_distances[from_index][to_index] = distance;
                vertex_distances[to_index][from_index] = distance;
            }
        }

        // Skip vertices that can never be chosen to be part of the solution.
        vertex_indices
            .iter_mut()
            .for_each(|cluster_vertex_indices| {
                prune_suboptimal_vertices(cluster_vertex_indices, &vertex_distances)
            });

        a_star_search(&vertex_indices, &vertex_distances)
            .context("Cannot find minimum cycle distance")

        // held_karp_search(&vertex_indices, &vertex_distances)
        //     .context("Cannot find minimum cycle distance")
    }

    fn prune_suboptimal_vertices(
        cluster_vertex_indices: &mut Vec<usize>,
        vertex_distances: &[Vec<u32>],
    ) {
        let Some(&cluster_first) = cluster_vertex_indices.first() else {
            return;
        };
        let Some(&cluster_last) = cluster_vertex_indices.last() else {
            return;
        };

        while let Some(pos) = cluster_vertex_indices.iter().position(|vertex_index| {
            cluster_vertex_indices.iter().any(|other| {
                if vertex_index == other {
                    return false;
                }

                vertex_distances[*vertex_index]
                    .iter()
                    .zip(vertex_distances[*other].iter())
                    .enumerate()
                    .all(|(index, (distance, other))| {
                        // Ignore distances within the cluster (including the vertex to itself).
                        (cluster_first..=cluster_last).contains(&index) || distance >= other
                    })
            })
        }) {
            cluster_vertex_indices.remove(pos);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "#####.#####
#.........#
#.######.##
#.........#
###.#.#####
#H.......H#
###########";

            assert_eq!(part_1(notes)?, 26);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "##########.##########
#...................#
#.###.##.###.##.#.#.#
#..A#.#..~~~....#A#.#
#.#...#.~~~~~...#.#.#
#.#.#.#.~~~~~.#.#.#.#
#...#.#.B~~~B.#.#...#
#...#....BBB..#....##
#C............#....C#
#####################";

            assert_eq!(part_2(notes)?, 38);

            Ok(())
        }
    }
}
