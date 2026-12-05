//! Exact owned-chip selection before breaking a single necessary chip.

use super::{ChangeTable, ChipAmount, ChipError, Inventory, Payment};

#[path = "subset.rs"]
mod subset;

impl Inventory {
    /// Returns (remaining, paid), preserving owned chips whenever exact payment exists.
    /// Manual overpayment returns the unused selected chips and any necessary change.
    /// # Errors
    /// Rejects mismatched solvers, unavailable selections, insufficient value or overflow.
    pub fn transfer(
        &self,
        payment: Payment<'_>,
        solver: &ChangeTable,
    ) -> Result<(Self, Self), ChipError> {
        if solver.denominations() != &self.denominations {
            return Err(ChipError::SolverMismatch);
        }
        match payment {
            Payment::Automatic(debit) => self.transfer_automatic(debit, solver),
            Payment::Manual { debit, counts } => {
                let untouched = self.subtract_counts(counts)?;
                let selected = Self::new(&self.denominations, counts, self.cap)?;
                let (returned, paid) = selected.transfer_automatic(debit, solver)?;
                Ok((untouched.merge(&returned)?, paid))
            }
        }
    }

    fn subtract_counts(&self, counts: &[u32]) -> Result<Self, ChipError> {
        if counts.len() != self.counts.len() {
            return Err(ChipError::Selection);
        }
        let remaining = self
            .counts
            .iter()
            .zip(counts)
            .map(|(owned, spent)| owned.checked_sub(*spent).ok_or(ChipError::Selection))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(&self.denominations, &remaining, self.cap)
    }

    fn transfer_automatic(
        &self,
        debit: ChipAmount,
        solver: &ChangeTable,
    ) -> Result<(Self, Self), ChipError> {
        let balance = self
            .value
            .checked_sub(debit)
            .map_err(|_| ChipError::InsufficientValue)?;
        solver.cap().check(balance)?;
        if debit == ChipAmount::ZERO {
            return Ok((self.clone(), self.empty()));
        }
        if debit == self.value {
            return Ok((self.empty(), self.clone()));
        }
        if debit.value() <= solver.cap().value() {
            let canonical = solver.counts(debit)?;
            if self
                .counts
                .iter()
                .zip(&canonical)
                .all(|(held, paid)| held >= paid)
            {
                return Ok((
                    self.subtract_counts(&canonical)?,
                    Self::new(&self.denominations, &canonical, self.cap)?,
                ));
            }
        }
        let mut paid = vec![0; self.counts.len()];
        let mut remainder = debit.value();
        for ((&coin, &owned), spent) in self
            .denominations
            .values()
            .iter()
            .zip(&self.counts)
            .zip(&mut paid)
            .rev()
        {
            let count = u64::from(owned).min(remainder / coin);
            *spent = u32::try_from(count).map_err(|_| ChipError::CountOverflow)?;
            remainder -= count * coin;
        }
        if remainder != 0
            && let Some(exact) = subset::select(self, debit)?
        {
            paid = exact;
            remainder = 0;
        }
        let untouched = self.subtract_counts(&paid)?;
        let paid = Self::new(&self.denominations, &paid, self.cap)?;
        if remainder == 0 {
            return Ok((untouched, paid));
        }
        let mut counts = untouched.counts;
        let (&coin, owned) = self
            .denominations
            .values()
            .iter()
            .zip(&mut counts)
            .find(|(coin, owned)| **coin > remainder && **owned > 0)
            .ok_or(ChipError::SolverInvariant)?;
        *owned -= 1;
        let remaining =
            self.add_chips(counts, solver.counts(ChipAmount::new(coin - remainder)?)?)?;
        let paid = paid.add_chips(
            paid.counts.clone(),
            solver.counts(ChipAmount::new(remainder)?)?,
        )?;
        Ok((remaining, paid))
    }
}
