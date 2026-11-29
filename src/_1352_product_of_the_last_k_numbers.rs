//! Solution for https://leetcode.com/problems/product-of-the-last-k-numbers
//! 1352. Product of the Last K Numbers

struct ProductOfNumbers {
    prefix: Vec<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl ProductOfNumbers {
    fn new() -> Self {
        Self { prefix: Vec::new() }
    }

    fn add(&mut self, num: i32) {
        if num == 0 {
            self.prefix.clear();
        } else {
            self.prefix.push(self.prefix.last().unwrap_or(&1) * num);
        }
    }

    fn get_product(&self, k: i32) -> i32 {
        let k = k as usize;
        let last_index = self.prefix.len() - 1;

        if k > last_index + 1 {
            return 0;
        } else if k > last_index {
            return self.prefix[last_index];
        } else {
            return self.prefix[last_index] / self.prefix[last_index - k];
        }
    }
}

/**
 * Your ProductOfNumbers object will be instantiated and called as such:
 * let obj = ProductOfNumbers::new();
 * obj.add(num);
 * let ret_2: i32 = obj.get_product(k);
 */

// << ---------------- Code below here is only for local use ---------------- >>

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case() {
        let mut products = ProductOfNumbers::new();
        products.add(3);
        products.add(0);
        products.add(2);
        products.add(5);
        products.add(4);
        println!("{:?}", products);
        assert_eq!(20, products.get_product(2));
        assert_eq!(40, products.get_product(3));
        assert_eq!(0, products.get_product(4));
        products.add(8);
        assert_eq!(32, products.get_product(2));
    }
}
