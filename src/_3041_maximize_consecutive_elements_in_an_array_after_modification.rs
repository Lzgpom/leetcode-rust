//! Solution for https://leetcode.com/problems/maximize-consecutive-elements-in-an-array-after-modification
//! 3041. Maximize Consecutive Elements in an Array After Modification

impl Solution {
    pub fn max_selected_elements(mut nums: Vec<i32>) -> i32 {
        nums.sort_unstable();

        let mut result = 1;
        let mut state = (1, 1);

        for &[prev, curr] in nums.array_windows() {
            let (unchanged, increased) = state;
            state = match curr - prev {
                0 => (unchanged, unchanged + 1),
                1 => (unchanged + 1, increased + 1),
                2 => (increased + 1, 1),
                _ => (1, 1),
            };
            result = result.max(state.0).max(state.1);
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
