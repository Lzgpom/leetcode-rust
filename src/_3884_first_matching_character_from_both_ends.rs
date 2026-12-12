//! Solution for https://leetcode.com/problems/first-matching-character-from-both-ends
//! 3884. First Matching Character From Both Ends

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let chars = s.as_bytes();
        let n = chars.len();

        for i in 0..n {
            if chars[i] == chars[n - i - 1] {
                return i as i32;
            }
        }

        return -1;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("abcacbd", 1)]
    #[case("abc", 1)]
    #[case("abcdab", -1)]
    fn case(#[case] s: String, #[case] expected: i32) {
        let actual = Solution::first_matching_index(s);
        assert_eq!(actual, expected);
    }
}
