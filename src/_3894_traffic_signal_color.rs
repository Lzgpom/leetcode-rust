//! Solution for https://leetcode.com/problems/traffic-signal-color
//! 3894. Traffic Signal Color

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        match timer {
            0 => "Green".into(),
            30 => "Orange".into(),
            30..=90 => "Red".into(),
            _ => "Invalid".into(),
        }
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(60, "Red")]
    #[case(30, "Orange")]
    #[case(5, "Invalid")]
    fn case(#[case] timer: i32, #[case] expected: String) {
        let actual = Solution::traffic_signal(timer);
        assert_eq!(actual, expected);
    }
}
