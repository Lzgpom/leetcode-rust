//! Solution for https://leetcode.com/problems/smallest-string-with-swaps
//! 1202. Smallest String With Swaps

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let graph = Self::create_graph(pairs);
        let mut result = s;
        let mut seen = HashSet::new();

        for i in 0..result.len() {
            if !seen.contains(&i) {
                let group = Self::bfs(i, &graph)
                    .iter()
                    .map(|&i| i)
                    .sorted()
                    .collect_vec();

                group.iter().for_each(|&i| {
                    seen.insert(i);
                });

                let chars = group.iter().map(|&i| result.as_bytes()[i]).sorted();
                for (i, char) in group.into_iter().zip(chars) {
                    unsafe {
                        result.as_bytes_mut()[i] = char;
                    }
                }
            }
        }

        return result;
    }

    fn bfs(node: usize, graph: &HashMap<usize, HashSet<usize>>) -> HashSet<usize> {
        let mut seen = HashSet::new();
        let mut queue = Vec::new();
        queue.push(node);

        while let Some(node) = queue.pop() {
            seen.insert(node);

            match graph.get(&node) {
                Some(edges) => {
                    for edge in edges {
                        if !seen.contains(edge) {
                            queue.push(*edge);
                        }
                    }
                }
                None => (),
            }
        }

        return seen;
    }

    fn create_graph(pairs: Vec<Vec<i32>>) -> HashMap<usize, HashSet<usize>> {
        let mut graph = HashMap::new();

        for pair in pairs {
            let node_a = pair[0] as usize;
            let node_b = pair[1] as usize;
            Self::insert_edge(&mut graph, node_a, node_b);
            Self::insert_edge(&mut graph, node_b, node_a);
        }

        return graph;
    }

    fn insert_edge(graph: &mut HashMap<usize, HashSet<usize>>, from: usize, to: usize) {
        graph.entry(from).or_insert(HashSet::new()).insert(to);
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("dcab", vec![vec![0,3],vec![1,2]], "bacd")]
    #[case("dcab", vec![vec![0,3],vec![1,2],vec![0,2]], "abcd")]
    #[case("cba", vec![vec![0,1],vec![1,2]], "abc")]
    fn case(#[case] s: String, #[case] pairs: Vec<Vec<i32>>, #[case] expected: String) {
        let actual = Solution::smallest_string_with_swaps(s, pairs);
        assert_eq!(actual, expected);
    }
}
