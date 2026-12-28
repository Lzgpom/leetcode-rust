//! Solution for https://leetcode.com/problems/minimum-lights-to-illuminate-a-road
//! 3964. Minimum Lights to Illuminate a Road

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut light_places = vec![false; n];

        for (i, &light) in lights.iter().enumerate() {
            let v = light as usize;
            if light > 0 {
                let from = i.checked_sub(v).unwrap_or(0);
                let to = (i + v).min(n - 1);

                for j in from..=to {
                    light_places[j] = true
                }
            }
        }

        let mut unlight: usize = 0;
        let mut new_lights: usize = 0;

        for light_place in light_places {
            if !light_place {
                unlight += 1;
            } else {
                new_lights += unlight.div_ceil(3);
                unlight = 0;
            }
        }

        new_lights += unlight.div_ceil(3);
        return new_lights as i32;
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(vec![0,0,0,0], 2)]
    #[case(vec![0,0,0,2,0], 1)]
    fn case(#[case] lights: Vec<i32>, #[case] expected: i32) {
        let actual = Solution::min_lights(lights);
        assert_eq!(actual, expected);
    }
}
