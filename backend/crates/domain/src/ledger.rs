use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgerEntryType {
    Debit,
    Credit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposedLedgerEntry {
    pub account_code: String,
    pub entry_type: LedgerEntryType,
    pub amount_idr: i64,
}

/// Memastikan sebuah transaksi double-entry memiliki minimal 2 baris positif dan SUM(debit) == SUM(credit).
pub fn validate_balanced_group(entries: &[ProposedLedgerEntry]) -> Result<i64, DomainError> {
    if entries.len() < 2 {
        return Err(DomainError::Validation(
            "transaksi ledger minimal memiliki 2 entri (debit & credit)".to_string(),
        ));
    }

    let mut debit_idr: i64 = 0;
    let mut credit_idr: i64 = 0;

    for entry in entries {
        if entry.account_code.trim().is_empty() {
            return Err(DomainError::Validation(
                "kode akun ledger wajib diisi".to_string(),
            ));
        }
        if entry.amount_idr <= 0 {
            return Err(DomainError::Validation(
                "nominal entri ledger harus > 0".to_string(),
            ));
        }
        match entry.entry_type {
            LedgerEntryType::Debit => {
                debit_idr = debit_idr
                    .checked_add(entry.amount_idr)
                    .ok_or(DomainError::ArithmeticOverflow)?;
            }
            LedgerEntryType::Credit => {
                credit_idr = credit_idr
                    .checked_add(entry.amount_idr)
                    .ok_or(DomainError::ArithmeticOverflow)?;
            }
        }
    }

    if debit_idr != credit_idr {
        return Err(DomainError::UnbalancedLedger {
            debit_idr,
            credit_idr,
        });
    }

    Ok(debit_idr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_balanced_escrow_split() {
        let total = validate_balanced_group(&[
            ProposedLedgerEntry {
                account_code: "liability:escrow_hold".to_string(),
                entry_type: LedgerEntryType::Debit,
                amount_idr: 500_000,
            },
            ProposedLedgerEntry {
                account_code: "payable:vendor:v1".to_string(),
                entry_type: LedgerEntryType::Credit,
                amount_idr: 425_000,
            },
            ProposedLedgerEntry {
                account_code: "revenue:platform_margin".to_string(),
                entry_type: LedgerEntryType::Credit,
                amount_idr: 75_000,
            },
        ])
        .unwrap();

        assert_eq!(total, 500_000);
    }

    #[test]
    fn rejects_unbalanced_entries() {
        let err = validate_balanced_group(&[
            ProposedLedgerEntry {
                account_code: "liability:escrow_hold".to_string(),
                entry_type: LedgerEntryType::Debit,
                amount_idr: 500_000,
            },
            ProposedLedgerEntry {
                account_code: "payable:vendor:v1".to_string(),
                entry_type: LedgerEntryType::Credit,
                amount_idr: 499_999,
            },
        ])
        .unwrap_err();

        assert_eq!(
            err,
            DomainError::UnbalancedLedger {
                debit_idr: 500_000,
                credit_idr: 499_999
            }
        );
    }
}
