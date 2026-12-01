//! Solution for https://leetcode.com/problems/apply-discount-every-n-orders
//! 1357. Apply Discount Every n Orders

use std::collections::HashMap;

struct Cashier {
    product_price: HashMap<i32, i32>,
    discount: f64,
    discount_n: i32,
    purchases: i32,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        Self {
            product_price: products.into_iter().zip(prices.into_iter()).collect(),
            discount: (100f64 - discount as f64) / 100f64,
            discount_n: n,
            purchases: 0,
        }
    }

    fn get_bill(&mut self, products: Vec<i32>, amount: Vec<i32>) -> f64 {
        let total: f64 = products
            .iter()
            .map(|product| self.product_price.get(&product).unwrap_or(&0))
            .zip(amount.iter())
            .map(|(price, amount)| price * amount)
            .sum::<i32>() as f64;

        self.purchases += 1;
        if self.purchases % self.discount_n == 0 {
            return total * self.discount;
        } else {
            return total;
        }
    }
}

/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */

// << ---------------- Code below here is only for local use ---------------- >>

#[cfg(test)]
mod tests {
    use super::*;
}
