//! Solution for https://leetcode.com/problems/minimum-score-by-changing-two-elements
//! 2567. Minimum Score by Changing Two Elements

impl Solution {
    pub fn minimize_sum(nums: Vec<i32>) -> i32 {
        let mut nums = nums;
        let n = nums.len();
        nums.sort_unstable();

        return (nums[n - 1] - nums[2])
            .min(nums[n - 2] - nums[1])
            .min(nums[n - 3] - nums[0]);
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![1,4,7,8,5], 3)]
    #[case(vec![1,4,3], 0)]
    #[case(vec![59,27,9,81,33], 24)]
    fn case(#[case] nums: Vec<i32>, #[case] expected: i32) {
        let actual = Solution::minimize_sum(nums);
        assert_eq!(actual, expected);
    }
}
