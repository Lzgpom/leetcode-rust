//! Solution for https://leetcode.com/problems/replace-elements-in-an-array
//! 2295. Replace Elements in an Array

use std::collections::HashMap;

#[derive(Debug)]
struct Mutation {
    num: i32,
    order: usize,
}

impl Mutation {
    fn new(num: i32, order: usize) -> Self {
        Self { num, order }
    }
}

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mutations: HashMap<i32, Mutation> = operations
            .into_iter()
            .enumerate()
            .map(|(i, operation)| (operation[0], Mutation::new(operation[1], i)))
            .collect();

        return nums
            .iter()
            .map(|num| Self::apply_mutations(&mutations, num))
            .collect();
    }

    fn apply_mutations(mutations: &HashMap<i32, Mutation>, num: &i32) -> i32 {
        let mut mutation_order = 0usize;
        let mut result = num;
        while let Some(next) = mutations.get(result) {
            if next.order < mutation_order {
                break;
            }

            result = &next.num;
            mutation_order = next.order;
        }

        return *result;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![1,2,4,6], vec![vec![1,3],vec![4,7],vec![6,1]], vec![3,2,7,1])]
    #[case(vec![1,2], vec![vec![1,3],vec![2,1],vec![3,2]], vec![2,1])]
    fn case(#[case] nums: Vec<i32>, #[case] operations: Vec<Vec<i32>>, #[case] expected: Vec<i32>) {
        let actual = Solution::array_change(nums, operations);
        assert_eq!(actual, expected);
    }
}
