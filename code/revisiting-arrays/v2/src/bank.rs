use crate::reduce;

/// Money moving from one person to another.
#[derive(Debug)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub sum: i64,
}

impl Transaction {
    pub fn new(from: &Account, to: &Account, sum: i64) -> Self {
        Transaction {
            from: from.name.clone(),
            to: to.name.clone(),
            sum,
        }
    }
}

/// Someone's bank account.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub name: String,
    pub balance: i64,
}

/// Works out how much money `name` has, given everything they sent and received.
pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
    let adjust_balance = |balance: i64, transaction: &Transaction| {
        if transaction.from == name {
            return balance - transaction.sum;
        }
        if transaction.to == name {
            return balance + transaction.sum;
        }
        balance
    };
    reduce(transactions, adjust_balance, 0)
}

/// Returns the account as it looks after all the transactions.
pub fn new_balance_for(account: &Account, transactions: &[Transaction]) -> Account {
    reduce(transactions, apply_transaction, account.clone())
}

fn apply_transaction(mut account: Account, transaction: &Transaction) -> Account {
    if transaction.from == account.name {
        account.balance -= transaction.sum;
    }
    if transaction.to == account.name {
        account.balance += transaction.sum;
    }
    account
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balance_for_adds_money_received_and_subtracts_money_sent() {
        let transactions = vec![
            Transaction {
                from: "Alice".to_string(),
                to: "Bob".to_string(),
                sum: 100,
            },
            Transaction {
                from: "Carol".to_string(),
                to: "Alice".to_string(),
                sum: 25,
            },
        ];

        assert_eq!(balance_for(&transactions, "Bob"), 100);
        assert_eq!(balance_for(&transactions, "Alice"), -75);
        assert_eq!(balance_for(&transactions, "Carol"), -25);
    }

    #[test]
    fn new_balance_for_applies_every_transaction_to_an_account() {
        // given
        let alice = Account {
            name: "Alice".to_string(),
            balance: 100,
        };
        let bob = Account {
            name: "Bob".to_string(),
            balance: 75,
        };
        let carol = Account {
            name: "Carol".to_string(),
            balance: 200,
        };
        let transactions = vec![
            Transaction::new(&bob, &alice, 100),
            Transaction::new(&carol, &bob, 25),
        ];

        // then
        assert_eq!(new_balance_for(&alice, &transactions).balance, 200);
        assert_eq!(new_balance_for(&bob, &transactions).balance, 0);
        assert_eq!(new_balance_for(&carol, &transactions).balance, 175);
    }
}
