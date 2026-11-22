//! Solution for https://leetcode.com/problems/check-if-all-as-appears-before-all-bs
//! 2124. Check if All A's Appears Before All B's

impl Solution {
    pub fn check_string(s: String) -> bool {
        let mut found = false;
        for char in s.chars() {
            match char {
                'b' => found = true,
                _ => {
                    if found {
                        return false;
                    }
                }
            }
        }

        return true;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("aaabbb", true)]
    #[case("abab", false)]
    #[case("bbb", true)]
    fn case(#[case] s: String, #[case] expected: bool) {
        let actual = Solution::check_string(s);
        assert_eq!(actual, expected);
    }
}
