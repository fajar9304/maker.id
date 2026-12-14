use maker_domain::ledger::{validate_balanced_group, LedgerEntryType, ProposedLedgerEntry};
use maker_domain::DomainError;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("kesalahan database: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("kesalahan migrasi: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("pelanggaran aturan domain: {0}")]
    Domain(#[from] DomainError),
    #[error("akun ledger tidak ditemukan: {0}")]
    LedgerAccountNotFound(String),
}

pub async fn create_pool(database_url: &str) -> Result<PgPool, DbError> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), DbError> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

/// Mencatat grup entri double-entry secara atomik di dalam satu transaksi PostgreSQL.
/// Wajib seimbang (SUM(debit) == SUM(credit)) dan menggunakan `idempotency_key` unik.
pub async fn insert_balanced_ledger_entries(
    tx: &mut Transaction<'_, Postgres>,
    tx_group_id: Uuid,
    reference_type: &str,
    reference_id: Uuid,
    idempotency_prefix: &str,
    description: &str,
    entries: &[ProposedLedgerEntry],
) -> Result<(), DbError> {
    validate_balanced_group(entries)?;

    for (idx, entry) in entries.iter().enumerate() {
        // ponytail: gunakan sqlx::query runtime-checked sampai Postgres lokal aktif untuk sqlx prepare | trigger: docker Postgres dev aktif
        let account_id: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM ledger_accounts WHERE code = $1")
                .bind(&entry.account_code)
                .fetch_optional(&mut **tx)
                .await?;

        let account_id =
            account_id.ok_or_else(|| DbError::LedgerAccountNotFound(entry.account_code.clone()))?;

        let entry_type_str = match entry.entry_type {
            LedgerEntryType::Debit => "debit",
            LedgerEntryType::Credit => "credit",
        };
        let row_idempotency = format!("{idempotency_prefix}:{idx}");

        sqlx::query(
            "INSERT INTO ledger_entries
             (tx_group_id, account_id, entry_type, amount_idr, reference_type, reference_id, idempotency_key, description)
             VALUES ($1, $2, $3::ledger_entry_type, $4, $5, $6, $7, $8)",
        )
        .bind(tx_group_id)
        .bind(account_id)
        .bind(entry_type_str)
        .bind(entry.amount_idr)
        .bind(reference_type)
        .bind(reference_id)
        .bind(row_idempotency)
        .bind(description)
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}
