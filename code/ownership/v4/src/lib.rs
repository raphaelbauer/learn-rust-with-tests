use std::fmt;

/// An amount of Bitcoin.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd)]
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
    ///
    /// Fails, leaving the balance untouched, if the wallet holds less than `amount`.
    pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), String> {
        if amount > self.balance {
            return Err(String::from("cannot withdraw more than the balance"));
        }

        self.balance.0 -= amount.0;
        Ok(())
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
        let result = wallet.withdraw(Bitcoin(10));

        // then
        assert_no_error(result);
        assert_balance(&wallet, Bitcoin(10));
    }

    #[test]
    fn withdraw_refuses_to_take_more_than_the_balance() {
        // given
        let mut wallet = Wallet {
            balance: Bitcoin(20),
        };

        // when
        let result = wallet.withdraw(Bitcoin(100));

        // then
        assert_error(result, "cannot withdraw more than the balance");
        assert_balance(&wallet, Bitcoin(20));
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

    #[track_caller]
    fn assert_no_error(result: Result<(), String>) {
        if let Err(err) = result {
            panic!("got an error but didn't want one: {err}");
        }
    }

    #[track_caller]
    fn assert_error(result: Result<(), String>, want: &str) {
        match result {
            Ok(()) => panic!("wanted an error but didn't get one"),
            Err(got) => assert_eq!(got, want),
        }
    }
}
