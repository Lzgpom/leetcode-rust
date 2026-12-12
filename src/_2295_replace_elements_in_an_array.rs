//! Solution for https://leetcode.com/problems/replace-elements-in-an-array
//! 2295. Replace Elements in an Array

use std::collections::HashMap;

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut nums = nums;
        let mut indexes: HashMap<i32, usize> =
            nums.iter().enumerate().map(|(i, &num)| (num, i)).collect();

        for operation in operations {
            match indexes.remove(&operation[0]) {
                Some(index) => {
                    nums[index] = operation[1];
                    indexes.insert(operation[1], index);
                }
                None => (),
            }
        }

        return nums;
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
