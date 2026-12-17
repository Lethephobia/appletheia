use serde::{Deserialize, Serialize};

use crate::currency::CurrencyAmount;

use super::AccountBalanceError;

/// Represents an account's total and reserved amounts.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawAccountBalance")]
pub struct AccountBalance {
    total: CurrencyAmount,
    reserved: CurrencyAmount,
}

impl AccountBalance {
    /// Creates a zero account balance.
    pub fn new() -> Self {
        Self {
            total: CurrencyAmount::zero(),
            reserved: CurrencyAmount::zero(),
        }
    }

    /// Returns the total balance.
    pub const fn total(&self) -> CurrencyAmount {
        self.total
    }

    /// Returns the reserved smallest-unit quantity.
    pub const fn reserved(&self) -> CurrencyAmount {
        self.reserved
    }

    /// Returns the available balance.
    pub fn available(&self) -> Result<CurrencyAmount, AccountBalanceError> {
        Ok(self.total.try_sub(&self.reserved)?)
    }

    /// Returns a new balance with deposited amount.
    pub fn deposit(&self, amount: CurrencyAmount) -> Result<Self, AccountBalanceError> {
        Ok(Self {
            total: self.total.try_add(&amount)?,
            reserved: self.reserved,
        })
    }

    /// Returns a new balance with withdrawn amount.
    pub fn withdraw(&self, amount: CurrencyAmount) -> Result<Self, AccountBalanceError> {
        let total = self.total.try_sub(&amount)?;
        Self::try_from_amounts(total, self.reserved)
    }

    /// Returns a new balance with amount reserved.
    pub fn reserve(&self, amount: CurrencyAmount) -> Result<Self, AccountBalanceError> {
        let reserved = self.reserved.try_add(&amount)?;
        Self::try_from_amounts(self.total, reserved)
    }

    /// Returns a new balance with reserved amount released.
    pub fn release(&self, amount: CurrencyAmount) -> Result<Self, AccountBalanceError> {
        Ok(Self {
            total: self.total,
            reserved: self
                .reserved
                .try_sub(&amount)
                .map_err(|_| AccountBalanceError::InsufficientReservedBalance)?,
        })
    }

    /// Returns a new balance with reserved amount committed.
    pub fn commit(&self, amount: CurrencyAmount) -> Result<Self, AccountBalanceError> {
        let reserved = self
            .reserved
            .try_sub(&amount)
            .map_err(|_| AccountBalanceError::InsufficientReservedBalance)?;
        let total = self.total.try_sub(&amount)?;
        Ok(Self { total, reserved })
    }

    fn try_from_amounts(
        total: CurrencyAmount,
        reserved: CurrencyAmount,
    ) -> Result<Self, AccountBalanceError> {
        if reserved > total {
            return Err(AccountBalanceError::InvalidReservedBalance);
        }
        Ok(Self { total, reserved })
    }
}

#[derive(Deserialize)]
struct RawAccountBalance {
    total: CurrencyAmount,
    reserved: CurrencyAmount,
}

impl TryFrom<RawAccountBalance> for AccountBalance {
    type Error = AccountBalanceError;

    fn try_from(value: RawAccountBalance) -> Result<Self, Self::Error> {
        Self::try_from_amounts(value.total, value.reserved)
    }
}

impl Default for AccountBalance {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{AccountBalance, AccountBalanceError};
    use crate::currency::CurrencyAmount;

    #[test]
    fn deserialization_rejects_reservations_above_the_total() {
        let invalid = serde_json::json!({"total": "100", "reserved": "101"});
        assert!(serde_json::from_value::<AccountBalance>(invalid).is_err());

        let json = serde_json::json!({"total": "100", "reserved": "100"});
        let balance: AccountBalance = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(balance.available().unwrap(), CurrencyAmount::zero());
        assert_eq!(serde_json::to_value(balance).unwrap(), json);
    }

    #[test]
    fn reserve_and_commit_update_reserved_and_total_independently() {
        let balance = AccountBalance::new()
            .deposit(CurrencyAmount::new(1_000))
            .expect("deposit should succeed")
            .reserve(CurrencyAmount::new(400))
            .expect("reserve should succeed")
            .commit(CurrencyAmount::new(250))
            .expect("commit should succeed");

        assert_eq!(balance.total(), CurrencyAmount::new(750));
        assert_eq!(balance.reserved(), CurrencyAmount::new(150));
        assert_eq!(
            balance.available().expect("available should be valid"),
            CurrencyAmount::new(600)
        );
    }

    #[test]
    fn cannot_reserve_more_than_total() {
        let error = AccountBalance::new()
            .reserve(CurrencyAmount::new(1))
            .expect_err("reserve should fail");

        assert!(matches!(error, AccountBalanceError::InvalidReservedBalance));
    }
}
