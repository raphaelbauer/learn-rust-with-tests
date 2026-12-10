/// A wallet that holds a balance.
#[derive(Debug, Default)]
pub struct Wallet {
    balance: u64,
}

impl Wallet {
    /// Adds `amount` to the balance.
    pub fn deposit(&mut self, amount: u64) {
        self.balance += amount;
    }

    /// Returns the current balance.
    pub fn balance(&self) -> u64 {
        self.balance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_adds_to_the_balance() {
        let mut wallet = Wallet::default();

        wallet.deposit(10);

        assert_eq!(wallet.balance(), 10);
    }
}
