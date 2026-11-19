//! HW-RS-05-MODEL: банковский счёт.
//! Поля структуры и тела методов заполняет ученик.

pub struct Account {
    owner: String,
    balance: u64,
}

impl Account {
    pub fn new(owner: String, initial_balance: u64) -> Self {
        Account {
            owner,
            balance: initial_balance,
        }
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    pub fn deposit(&mut self, amount: u64) {
        self.balance += amount;
    }

    pub fn withdraw(&mut self, amount: u64) -> u64 {
        self.balance = self.balance.saturating_sub(amount);

        self.balance
    }

    pub fn close(self) -> u64 {
        self.balance
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }
}
