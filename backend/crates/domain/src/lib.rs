pub mod brief;
pub mod ledger;
pub mod money;
pub mod ticket;

use thiserror::Error;

/// Error domain murni tanpa ketergantungan HTTP atau database.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("input tidak valid: {0}")]
    Validation(String),
    #[error("overflow aritmetika nominal Rupiah")]
    ArithmeticOverflow,
    #[error("transisi status tiket tidak diizinkan dari {from:?} dengan event {event:?}")]
    InvalidTicketTransition {
        from: ticket::TicketStatus,
        event: ticket::TicketEvent,
    },
    #[error("foto/video QC wajib diunggah sebelum status ready_to_ship")]
    QcMediaRequired,
    #[error("entri ledger tidak seimbang: debit={debit_idr}, credit={credit_idr}")]
    UnbalancedLedger { debit_idr: i64, credit_idr: i64 },
}
