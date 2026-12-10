use std::fmt;

/// An amount of Bitcoin.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bitcoin(pub u64);

impl fmt::Display for Bitcoin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} BTC", self.0)
    }
}

/// A wallet that holds a balance of Bitcoin.
#[derive(Debug, Default)]
pub struct Wallet {
    balance: Bitcoin,
}

impl Wallet {
    /// Adds `amount` to the balance.
    pub fn deposit(&mut self, amount: Bitcoin) {
        self.balance.0 += amount.0;
    }

    /// Takes `amount` from the balance.
    pub fn withdraw(&mut self, amount: Bitcoin) {
        self.balance.0 -= amount.0;
    }

    /// Returns the current balance.
    pub fn balance(&self) -> Bitcoin {
        self.balance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_adds_to_the_balance() {
        // given
        let mut wallet = Wallet::default();

        // when
        wallet.deposit(Bitcoin(10));

        // then
        assert_balance(&wallet, Bitcoin(10));
    }

    #[test]
    fn withdraw_takes_from_the_balance() {
        // given
        let mut wallet = Wallet {
            balance: Bitcoin(20),
        };

        // when
        wallet.withdraw(Bitcoin(10));

        // then
        assert_balance(&wallet, Bitcoin(10));
    }

    #[test]
    fn bitcoin_displays_with_its_unit() {
        let got = Bitcoin(10).to_string();

        assert_eq!(got, "10 BTC");
    }

    #[track_caller]
    fn assert_balance(wallet: &Wallet, want: Bitcoin) {
        let got = wallet.balance();
        assert_eq!(got, want, "got {got}, want {want}");
    }
}
