use std::collections::HashMap;

/// Adapts [Held–Karp algorithm](https://en.wikipedia.org/wiki/Held–Karp_algorithm) to work with
/// clusters.
#[allow(dead_code)]
pub(crate) fn held_karp_search(
    vertex_indices: &[Vec<usize>],
    vertex_distances: &[Vec<u32>],
) -> Option<u32> {
    // {(visited_clusters, last_visited_vertex_index) => shortest_distance}
    let mut shortest_distances = HashMap::from([((1, 0), 0)]);

    // Extend until all clusters are visited.
    for _ in 1..vertex_indices.len() {
        shortest_distances =
            extend_visited_clusters(shortest_distances, vertex_indices, vertex_distances);
    }

    // Close off the cycle.
    shortest_distances
        .into_iter()
        .map(|((_, last_visited_vertex_index), shortest_distance)| {
            shortest_distance + vertex_distances[last_visited_vertex_index][0]
        })
        .min()
}

fn extend_visited_clusters(
    shortest_distances: HashMap<(usize, usize), u32>,
    vertex_indices: &[Vec<usize>],
    vertex_distances: &[Vec<u32>],
) -> HashMap<(usize, usize), u32> {
    let mut extended_shortest_distances = HashMap::new();

    for ((visited_clusters, last_visited_vertex_index), shortest_distance) in shortest_distances {
        // For each unvisited cluster, add or update the distance to every next vertex.
        for (cluster_index, cluster_vertex_indices) in vertex_indices.iter().enumerate() {
            if visited_clusters & (1 << cluster_index) == (1 << cluster_index) {
                continue;
            }

            for &vertex_index in cluster_vertex_indices {
                let distance = vertex_distances[last_visited_vertex_index][vertex_index];

                let entry = extended_shortest_distances
                    .entry((visited_clusters | (1 << cluster_index), vertex_index))
                    .or_insert(u32::MAX);

                *entry = (*entry).min(shortest_distance + distance);
            }
        }
    }

    extended_shortest_distances
}
