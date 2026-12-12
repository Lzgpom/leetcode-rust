//! Solution for https://leetcode.com/problems/minimum-average-difference
//! 2256. Minimum Average Difference

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let prefix = Self::prefix_sum(nums);
        let mut min_average_difference = i64::MAX;
        let mut index = 0;

        for i in 0..n {
            let first_sum = prefix[i + 1];
            let first_count = i as i64 + 1;
            let first_average = first_sum / first_count;
            let last_sum = prefix[n] - prefix[i + 1];
            let last_count = (n - (i + 1)) as i64;
            let last_average = if last_count == 0 {
                0
            } else {
                last_sum / last_count
            };

            let average_difference = (first_average - last_average).abs();

            if average_difference < min_average_difference {
                min_average_difference = average_difference;
                index = i;
            }
        }

        return index as i32;
    }

    fn prefix_sum(nums: Vec<i32>) -> Vec<i64> {
        let mut result = Vec::with_capacity(nums.len());
        result.push(0);

        let mut previous = 0i64;

        for num in nums {
            let next = num as i64 + previous;
            result.push(next);

            previous = next;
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
    #[case(vec![2,5,3,9,5,3], 3)]
    #[case(vec![0], 0)]
    fn case(#[case] nums: Vec<i32>, #[case] expected: i32) {
        let actual = Solution::minimum_average_difference(nums);
        assert_eq!(actual, expected);
    }
}
