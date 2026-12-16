#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub owner: String,
    pub balance: u64,
    /// Signed change of every completed transfer, oldest first.
    pub history: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    SameAccount,
    NoSuchAccount(usize),
    Insufficient { needed: u64, available: u64 },
    Overflow,
}

#[derive(Debug, Default)]
pub struct Bank {
    accounts: Vec<Account>,
}

impl Bank {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, owner: &str, balance: u64) -> usize {
        self.accounts.push(Account {
            owner: owner.to_string(),
            balance,
            history: Vec::new(),
        });
        self.accounts.len() - 1
    }

    #[must_use]
    pub fn get(&self, id: usize) -> Option<&Account> {
        self.accounts.get(id)
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        let _ = (from, to, amount);
        todo!()
    }

    pub fn two_richest_mut(&mut self) -> Option<(&mut Account, &mut Account)> {
        todo!()
    }
}
