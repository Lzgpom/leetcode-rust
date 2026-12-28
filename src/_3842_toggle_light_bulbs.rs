//! Solution for https://leetcode.com/problems/toggle-light-bulbs
//! 3842. Toggle Light Bulbs

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on_bulbs = vec![false; 100];

        for bulb_index in bulbs {
            let index = (bulb_index - 1) as usize;
            on_bulbs[index] = !on_bulbs[index];
        }

        return on_bulbs
            .into_iter()
            .enumerate()
            .filter(|(_, state)| *state)
            .map(|(index, _)| (index + 1) as i32)
            .collect();
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![10,30,20,10], vec![20,30])]
    #[case(vec![100,100], vec![])]
    fn case(#[case] bulbs: Vec<i32>, #[case] expected: Vec<i32>) {
        let actual = Solution::toggle_light_bulbs(bulbs);
        assert_eq!(actual, expected);
    }
}
