use pathfinding::prelude::astar;

#[allow(dead_code)]
pub(crate) fn a_star_search(
    vertex_indices: &[Vec<usize>],
    vertex_distances: &[Vec<u32>],
) -> Option<u32> {
    // Precalculate the heuristic.
    let mut vertex_to_cluster_to_start_distances =
        vec![vec![0; vertex_indices.len()]; vertex_distances.len()];

    for &vertex_index in vertex_indices.iter().flatten() {
        for (cluster_index, cluster_vertex_indices) in vertex_indices.iter().enumerate() {
            if cluster_vertex_indices.contains(&vertex_index) {
                continue;
            }

            vertex_to_cluster_to_start_distances[vertex_index][cluster_index] =
                cluster_vertex_indices
                    .iter()
                    .map(|&index| {
                        vertex_distances[vertex_index][index] + vertex_distances[index][0]
                    })
                    .min()
                    .unwrap_or_default();
        }
    }

    astar(
        &(1, 0),
        |node| successors(node, vertex_indices, vertex_distances),
        |node| {
            heuristic(
                node,
                vertex_distances,
                &vertex_to_cluster_to_start_distances,
            )
        },
        |(visited_clusters, vertex_index)| {
            *visited_clusters == (1 << vertex_indices.len()) - 1 && *vertex_index == 0
        },
    )
    .map(|t| t.1)
}

fn successors(
    node: &(usize, usize),
    vertex_indices: &[Vec<usize>],
    vertex_distances: &[Vec<u32>],
) -> Vec<((usize, usize), u32)> {
    let (visited_clusters, last_visited_vertex_index) = *node;

    if visited_clusters == (1 << vertex_indices.len()) - 1 {
        return vec![(
            ((1 << vertex_indices.len()) - 1, 0),
            vertex_distances[last_visited_vertex_index][0],
        )];
    }

    let mut successors = Vec::new();

    for (cluster_index, cluster_vertex_indices) in vertex_indices.iter().enumerate() {
        if visited_clusters & (1 << cluster_index) == (1 << cluster_index) {
            continue;
        }

        for &vertex_index in cluster_vertex_indices {
            successors.push((
                (visited_clusters | (1 << cluster_index), vertex_index),
                vertex_distances[last_visited_vertex_index][vertex_index],
            ));
        }
    }

    successors
}

fn heuristic(
    node: &(usize, usize),
    vertex_distances: &[Vec<u32>],
    vertex_to_cluster_to_start_distances: &[Vec<u32>],
) -> u32 {
    // At a minimum, all the remaining vertices fall on the beeline back to the starting position.
    // If we must travel to at least 1 more cluster (doesn't matter which one) we pick the largest
    // vertex-to-cluster-to-start distance to maximise the cost.

    let (visited_clusters, last_visited_vertex_index) = *node;

    vertex_to_cluster_to_start_distances[last_visited_vertex_index]
        .iter()
        .enumerate()
        .filter_map(|(cluster_index, distance)| {
            (visited_clusters & (1 << cluster_index) == 0).then_some(*distance)
        })
        .max()
        .unwrap_or(vertex_distances[last_visited_vertex_index][0])
}
