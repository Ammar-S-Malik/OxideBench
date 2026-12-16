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
        if from == to {
            return Err(TransferError::SameAccount);
        }
        for id in [from, to] {
            if id >= self.accounts.len() {
                return Err(TransferError::NoSuchAccount(id));
            }
        }
        let [src, dst] = self
            .accounts
            .get_disjoint_mut([from, to])
            .map_err(|_| TransferError::SameAccount)?;
        if src.balance < amount {
            return Err(TransferError::Insufficient {
                needed: amount,
                available: src.balance,
            });
        }
        let new_dst = dst
            .balance
            .checked_add(amount)
            .ok_or(TransferError::Overflow)?;
        let delta = i64::try_from(amount).map_err(|_| TransferError::Overflow)?;
        src.balance -= amount;
        dst.balance = new_dst;
        src.history.push(-delta);
        dst.history.push(delta);
        Ok(())
    }

    pub fn two_richest_mut(&mut self) -> Option<(&mut Account, &mut Account)> {
        if self.accounts.len() < 2 {
            return None;
        }
        let mut order: Vec<usize> = (0..self.accounts.len()).collect();
        order.sort_by(|&a, &b| {
            self.accounts[b]
                .balance
                .cmp(&self.accounts[a].balance)
                .then(a.cmp(&b))
        });
        let [first, second] = self.accounts.get_disjoint_mut([order[0], order[1]]).ok()?;
        Some((first, second))
    }
}
