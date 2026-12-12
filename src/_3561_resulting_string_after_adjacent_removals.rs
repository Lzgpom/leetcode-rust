//! Solution for https://leetcode.com/problems/resulting-string-after-adjacent-removals
//! 3561. Resulting String After Adjacent Removals

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack = Vec::new();

        for &char in s.as_bytes() {
            if let Some(prev) = stack.pop() {
                if !Self::are_adjacent(char, prev) {
                    stack.push(prev);
                    stack.push(char);
                }
            } else {
                stack.push(char);
            }
        }

        return String::from_utf8(stack).unwrap();
    }

    fn are_adjacent(a: u8, b: u8) -> bool {
        a.abs_diff(b) == 1 || (a == b'a' && b == b'z') || (a == b'z' && b == b'a')
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("abc", "c")]
    #[case("adcb", "")]
    #[case("zadb", "db")]
    fn case(#[case] s: String, #[case] expected: String) {
        let actual = Solution::resulting_string(s);
        assert_eq!(actual, expected);
    }
}
