//! Solution for https://leetcode.com/problems/maximum-subarray-with-equal-products
//! 3411. Maximum Subarray With Equal Products

impl Solution {
    pub fn max_length(nums: Vec<i32>) -> i32 {
        let mut left = 0;
        let mut right = 0;

        let mut product = 1;
        let mut max = 2;
        while right < nums.len() {
            while Self::gcd(product, nums[right]) > 1 {
                product /= nums[left];
                left += 1;
            }

            product *= nums[right];
            max = max.max(right - left + 1);
            right += 1;
        }

        return max as i32;
    }

    fn gcd(a: i32, b: i32) -> i32 {
        let remainder = a % b;
        if remainder == 0 {
            return b;
        }

        return Self::gcd(b, remainder);
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![1,2,1,2,1,1,1], 5)]
    #[case(vec![2,3,4,5,6], 3)]
    #[case(vec![1,2,3,1,4,5,1], 5)]
    fn case(#[case] nums: Vec<i32>, #[case] expected: i32) {
        let actual = Solution::max_length(nums);
        assert_eq!(actual, expected);
    }
}
