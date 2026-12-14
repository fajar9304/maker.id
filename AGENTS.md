# AGENTS.md — Kontrak Agen Pengembang maker.id

**Identitas Proyek:** `maker.id` — Platform **Custom Order & Backstage Fulfillment** untuk **Knalpot Custom** dan **Merch/Grafir/Laser Custom** (opsi kemasan **Polos** & **Branding**). Tanpa marketplace publik di fase MVP.
**Stack Terkunci:** Rust (`Axum + Tokio + SQLx + usvg/resvg/image/dxf`), SvelteKit + Tailwind CSS + Konva.js, PostgreSQL 16+, Cloudflare R2, Xendit, Biteship.

## 1. Graph-First Token Efficiency (Wajib)
- Jika `graphify-out/graph.json` ada, **selalu query graph terlebih dahulu** (`graphify query "<pertanyaan>" --budget 1500` atau baca `graphify-out/GRAPH_REPORT.md`) sebelum melakukan pencarian/pembacaan banyak file.
- Baca file hanya pada rentang baris yang relevan (`StartLine`–`EndLine`).
- Setelah menambah/mengubah modul atau dokumen signifikan, perbarui graph (`--update`) atau pastikan git post-commit hook berjalan.

## 2. Disiplin Ponytail (Anti-Bloat & No Tech Debt)
Aktifkan skill `ponytail` sebelum menulis atau me-review kode. Ikuti **Decision Ladder** dari atas ke bawah:
1. **YAGNI:** Jika bukan cakupan MVP (`PRD.md`), jangan tulis.
2. **Stdlib:** Gunakan pustaka standar sebelum menambah crate/package baru.
3. **Native Platform:** Manfaatkan fitur bawaan PostgreSQL/Axum/SvelteKit/HTML.
4. **Existing Deps:** Gunakan dependency yang sudah ada di proyek.
5. **One-Liner:** Jangan buat helper/modul terpisah untuk logika trivial 1–3 baris.
6. **Minimum Viable Code:** Tulis kode terkecil yang aman dan mudah dibaca.
- Dilarang membuat trait/wrapper/factory untuk 1 implementasi tunggal.
- Kompromi sementara wajib ditandai komentar: `// ponytail: <alasan> | <trigger refactor>`.

## 3. Zero-Mistake Non-Negotiable Invariants
1. **Aritmetika Uang:** Wajib `i64` (satuan Rupiah penuh `*_idr`) / `BIGINT`. **Dilarang `f32`/`f64`.**
2. **Escrow & Ledger:** Mutasi saldo hanya boleh melalui `ledger_entries` (*append-only*, `SUM(debit) == SUM(credit)` per `tx_group_id`) + `idempotency_key`.
3. **Keamanan File Desain:** `SVG` upload **dilarang dirender mentah**. Wajib sanitasi via `usvg`/`resvg` -> `WebP` preview; file sumber hanya diakses Mitra pemilik tiket aktif via R2 Presigned URL 15 menit.
4. **Anti-IDOR:** Setiap query resource privat wajib memfilter `client_id` / `vendor_id` langsung di klausa `WHERE` SQL.
5. **Error Handling Rust:** Dilarang `.unwrap()`, `.expect()`, atau `panic!()` di kode produksi (hanya diizinkan dalam `#[cfg(test)]`).
6. **Instruksi Kemasan & QC:** Nilai `packaging_type` (`plain`, `maker_branded`, `custom_branded`) wajib tampil eksplisit di worksheet Mitra dan diverifikasi via foto QC sebelum status boleh menjadi `ready_to_ship`.

## 4. Standar Desain Frontend
Setiap perubahan UI di `frontend/` wajib mengaktifkan `gemini-frontend-design` + `svelte-studio-lean` dan mematuhi token warna, tipografi (maks 2 font + `tabular-nums`, 3 skala body), serta aturan komponen di [DESIGN_SYSTEM.md](file:///d:/Maker.ID/docs/DESIGN_SYSTEM.md).

## 5. Verification Gate (Definition of Done)
Agen **tidak boleh** menyatakan tugas selesai sebelum seluruh pemeriksaan yang relevan lulus tanpa peringatan:
- **Backend Rust:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- **Frontend SvelteKit:** `npm run check` dan test unit/komponen terkait.
- **Perubahan DB/API:** Cocokkan dengan [DATABASE_SCHEMA.sql](file:///d:/Maker.ID/docs/DATABASE_SCHEMA.sql) dan [API_CONTRACT.md](file:///d:/Maker.ID/docs/API_CONTRACT.md).

## 6. Peta Dokumen & Skills
- **Dokumen Inti:** [PRD.md](file:///d:/Maker.ID/PRD.md) · [ARCHITECTURE.md](file:///d:/Maker.ID/docs/ARCHITECTURE.md) · [API_CONTRACT.md](file:///d:/Maker.ID/docs/API_CONTRACT.md) · [DATABASE_SCHEMA.sql](file:///d:/Maker.ID/docs/DATABASE_SCHEMA.sql) · [DESIGN_SYSTEM.md](file:///d:/Maker.ID/docs/DESIGN_SYSTEM.md) · [AGENT_SOP.md](file:///d:/Maker.ID/docs/AGENT_SOP.md)
- **Workspace Skills (`.agents/skills/`):** `ponytail`, `rust-zero-mistake`, `svelte-studio-lean`, `gemini-frontend-design`, `graph-context-ops`.
