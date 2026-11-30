//! Solution for https://leetcode.com/problems/stone-removal-game
//! 3360. Stone Removal Game

impl Solution {
    pub fn can_alice_win(n: i32) -> bool {
        let mut stones = n;
        let mut alice_turn = true;

        for turn in (0..=10).rev() {
            if stones < turn {
                return !alice_turn;
            }

            stones -= turn;
            alice_turn = !alice_turn;
        }

        return false;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(12, true)]
    #[case(1, false)]
    fn case(#[case] n: i32, #[case] expected: bool) {
        let actual = Solution::can_alice_win(n);
        assert_eq!(actual, expected);
    }
}
