---
name: rust-zero-mistake
description: >-
  Zero-mistake engineering runbook for Rust backend services in maker.id (Axum, Tokio, SQLx,
  double-entry ledger, and native SVG/DXF/image sanitization). Use whenever creating, editing,
  reviewing, or testing files under backend/.
---

# Rust Zero-Mistake Runbook — maker.id

Gunakan panduan ini setiap kali menyentuh kode Rust di `backend/`.

## 1. Aturan Keras Kode Produksi
1. **Dilarang Panic di Runtime:** Dilarang `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()` di luar modul `#[cfg(test)]`. Gunakan `?` dan enum `AppError` terpusat yang mengimplementasikan `IntoResponse` sesuai envelope error di [API_CONTRACT.md](file:///d:/Maker.ID/docs/API_CONTRACT.md).
2. **Aritmetika Uang:** Seluruh nominal Rupiah wajib `i64` (`*_idr`), dengan pengecekan `checked_add` / `checked_mul` / `checked_sub` agar mustahil *integer overflow*. Dilarang `f32`/`f64`.
3. **Anti-IDOR di SQLx:** Gunakan macro `sqlx::query!` / `sqlx::query_as!` (compile-time verified). Query resource privat wajib menyertakan ownership filter di klausa `WHERE` (contoh: `AND client_id = $2` atau `AND vendor_id = $2`).

## 2. Pola Ledger & State Machine Atomik
1. Setiap mutasi status order/tiket yang melibatkan uang wajib berjalan dalam 1 `sqlx::Transaction` PostgreSQL:
   - Kunci baris relevan bila perlu (`SELECT ... FOR UPDATE`).
   - Cek `idempotency_key` terlebih dahulu.
   - Insert pasangan `debit` dan `credit` di `ledger_entries` dengan `tx_group_id` yang sama dan pastikan jumlah debit == kredit sebelum `tx.commit().await?`.
2. Transisi `ticket_status` wajib melalui fungsi murni di crate `domain` (misal `ProductionTicket::transition(from, event) -> Result<TicketStatus, DomainError>`), sehingga status ilegal (misal `ship` sebelum `qc_media_urls` terisi) ditolak oleh domain maupun HTTP `409 Conflict`.

## 3. Pipeline Sanitasi Media (`media-worker`)
1. Validasi batas ukuran (`<= 25 MB`) dan *magic bytes* sebelum memproses isi file.
2. `SVG`: parse lewat `usvg::Tree::from_data` (opsi aman tanpa external resource loader) -> render ke `resvg::Pixmap` -> encode `WebP`.
3. `DXF`: cek bounding box dimensi agar sesuai `print_area_mm` pada `product_templates`.
4. `PNG/JPG`: validasi dimensi/DPI dengan `image`.
5. Jalankan operasi CPU-bound (`usvg`/`resvg`/`image`) di `tokio::task::spawn_blocking` agar tidak memblokir thread async Axum.

## 4. Verification Gate Wajib (PowerShell 5.1)
Setiap perubahan Rust baru dianggap selesai bila seluruh perintah ini keluar dengan exit code `0`:
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
