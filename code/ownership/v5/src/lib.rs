use std::error::Error;
use std::fmt;

/// An amount of Bitcoin.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub struct Bitcoin(pub u64);

impl fmt::Display for Bitcoin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} BTC", self.0)
    }
}

/// Returned when a withdrawal asks for more than the wallet holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsufficientFundsError {
    pub requested: Bitcoin,
    pub available: Bitcoin,
}

impl fmt::Display for InsufficientFundsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "cannot withdraw {}, the balance is only {}",
            self.requested, self.available
        )
    }
}

impl Error for InsufficientFundsError {}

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
    pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), InsufficientFundsError> {
        if amount > self.balance {
            return Err(InsufficientFundsError {
                requested: amount,
                available: self.balance,
            });
        }

        self.balance.0 -= amount.0;
        Ok(())
    }

    /// Returns the current balance.
    pub fn balance(&self) -> Bitcoin {
        self.balance
    }
}

/// Moves `amount` from one wallet to another.
///
/// Nothing changes if `from` does not hold enough Bitcoin.
pub fn transfer(
    from: &mut Wallet,
    to: &mut Wallet,
    amount: Bitcoin,
) -> Result<(), InsufficientFundsError> {
    from.withdraw(amount)?;
    to.deposit(amount);
    Ok(())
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
        let want = InsufficientFundsError {
            requested: Bitcoin(100),
            available: Bitcoin(20),
        };
        assert_error(result, want);
        assert_balance(&wallet, Bitcoin(20));
    }

    #[test]
    fn transfer_moves_bitcoin_between_wallets() {
        // given
        let mut from = Wallet {
            balance: Bitcoin(20),
        };
        let mut to = Wallet::default();

        // when
        let result = transfer(&mut from, &mut to, Bitcoin(5));

        // then
        assert_no_error(result);
        assert_balance(&from, Bitcoin(15));
        assert_balance(&to, Bitcoin(5));
    }

    #[test]
    fn failed_transfer_leaves_both_wallets_unchanged() {
        // given
        let mut from = Wallet {
            balance: Bitcoin(20),
        };
        let mut to = Wallet::default();

        // when
        let result = transfer(&mut from, &mut to, Bitcoin(100));

        // then
        let want = InsufficientFundsError {
            requested: Bitcoin(100),
            available: Bitcoin(20),
        };
        assert_error(result, want);
        assert_balance(&from, Bitcoin(20));
        assert_balance(&to, Bitcoin(0));
    }

    #[test]
    fn bitcoin_displays_with_its_unit() {
        let got = Bitcoin(10).to_string();

        assert_eq!(got, "10 BTC");
    }

    #[test]
    fn insufficient_funds_error_explains_the_problem() {
        let err = InsufficientFundsError {
            requested: Bitcoin(100),
            available: Bitcoin(20),
        };

        assert_eq!(
            err.to_string(),
            "cannot withdraw 100 BTC, the balance is only 20 BTC"
        );
    }

    #[track_caller]
    fn assert_balance(wallet: &Wallet, want: Bitcoin) {
        let got = wallet.balance();
        assert_eq!(got, want, "got {got}, want {want}");
    }

    #[track_caller]
    fn assert_no_error(result: Result<(), InsufficientFundsError>) {
        if let Err(err) = result {
            panic!("got an error but didn't want one: {err}");
        }
    }

    #[track_caller]
    fn assert_error(result: Result<(), InsufficientFundsError>, want: InsufficientFundsError) {
        match result {
            Ok(()) => panic!("wanted an error but didn't get one"),
            Err(got) => assert_eq!(got, want),
        }
    }
}
