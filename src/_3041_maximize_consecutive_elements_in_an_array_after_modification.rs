//! Solution for https://leetcode.com/problems/maximize-consecutive-elements-in-an-array-after-modification
//! 3041. Maximize Consecutive Elements in an Array After Modification

use std::collections::HashMap;

impl Solution {
    pub fn max_selected_elements(mut nums: Vec<i32>) -> i32 {
        nums.sort_unstable();

        let mut result = 0;
        let mut dp: HashMap<i32, i32> = HashMap::new();

        for num in nums {
            let unchanged = dp
                .get(&num)
                .copied()
                .unwrap_or(0)
                .max(dp.get(&(num - 1)).copied().unwrap_or(0) + 1);

            let increased = dp
                .get(&(num + 1))
                .copied()
                .unwrap_or(0)
                .max(dp.get(&(num)).copied().unwrap_or(0) + 1);

            dp.insert(num, unchanged);
            dp.insert(num + 1, increased);

            result = result.max(unchanged).max(increased);
        }

        return result;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![2,1,5,1,1], 3)]
    #[case(vec![1,4,7,10], 1)]
    fn case(#[case] nums: Vec<i32>, #[case] expected: i32) {
        let actual = Solution::max_selected_elements(nums);
        assert_eq!(actual, expected);
    }
}
