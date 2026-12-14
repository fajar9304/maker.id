# Standard Operating Procedure (SOP) Agen Pengembang — maker.id

SOP ini mengatur alur kerja standar agar setiap agen yang mengerjakan **maker.id** menghasilkan kode yang **efisien token, zero-mistake, bebas over-engineering, dan nol technical debt tersembunyi**.

---

## 1. Siklus Kerja Wajib (6 Tahap Per Tugas)

Setiap permintaan fitur, perbaikan bug, atau refactor wajib melewati urutan berikut:

1. **Tahap 1 — Graph & Context Lookup (Hemat Token)**
   - Aktifkan skill `graph-context-ops`.
   - Jika `graphify-out/graph.json` tersedia, jalankan `graphify query "<topik>" --budget 1500` atau `graphify path` untuk menemukan file/simbol terkait tanpa membaca seluruh repo.
   - Baca hanya baris kode yang dibutuhkan (`StartLine`–`EndLine`).

2. **Tahap 2 — Contract Alignment**
   - Pastikan fitur termasuk dalam cakupan **MVP v1.1** di `PRD.md` (bukan fitur Fase 2/3 seperti etalase `@kreator`).
   - Cek kesesuaian endpoint di `docs/API_CONTRACT.md` dan tabel/constraint di `docs/DATABASE_SCHEMA.sql`. Jika ada perubahan kontrak, perbarui dokumen kontraknya bersamaan.

3. **Tahap 3 — Desain Diff Minimal (Ponytail Ladder)**
   - Aktifkan skill `ponytail`.
   - Rencanakan perubahan terkecil yang memenuhi spesifikasi. Tolak abstraksi spekulatif ("siapa tahu nanti butuh").

4. **Tahap 4 — Implementasi Terpandu Skill**
   - Untuk kode Rust (`backend/`): ikuti skill `rust-zero-mistake`.
   - Untuk kode SvelteKit/Konva (`frontend/`): ikuti skill `svelte-studio-lean`.

5. **Tahap 5 — Verification Gate (Wajib Lulus 100%)**
   - Jalankan linter, type-check, dan unit/integration test yang relevan.
   - Lakukan self-review diff menggunakan checklist **Pre-Merge** di Bagian 3 di bawah dan mode `ponytail-review`.

6. **Tahap 6 — Sync Graph & Debt Audit**
   - Pastikan tidak ada komentar `// ponytail:` yang tertinggal tanpa trigger yang jelas.
   - Commit atau jalankan `graphify` incremental update jika struktur file berubah signifikan.

---

## 2. Kebijakan Zero Tech Debt

1. **No Silent Debt:** Jika suatu kompromi terpaksa diambil demi keamanan atau batas lingkup saat ini, tandai tepat di atas baris terkait dengan format:
   `// ponytail: <alasan singkat> | trigger: <kapan harus direfactor>`
2. **Audit Berkala:** Sebelum merilis milestone (misal akhir modul Auth, Studio, Checkout, atau Vendor Portal), jalankan audit dengan prosedur `ponytail-debt` & `ponytail-audit` untuk menyapu kode mati (*dead code*), dependency menganggur, dan utang `// ponytail:` yang sudah mencapai triggernya.
3. **Aturan Ketergantungan (Dependency Hygiene):** Dilarang menambah crate Rust atau package npm jika fitur sudah tersedia di *stdlib*, crate terpasang, atau platform native.

---

## 3. Checklist Pre-Merge (Zero-Mistake Gate)

Sebelum menyatakan sebuah PR/task selesai, agen wajib memverifikasi seluruh poin berikut:

- [ ] **Scope MVP:** Tidak menyelundupkan fitur Fase 2/3 (seperti marketplace publik `@kreator`).
- [ ] **Keamanan Finansial:** Nominal memakai `i64`/`BIGINT` (`*_idr`), tidak ada `float`, mutasi ledger selalu seimbang (`debit == credit`) dan idempoten.
- [ ] **Keamanan File Upload:** Validasi *magic bytes*, batas 25 MB, `SVG` melalui `usvg`/`resvg`, file privat tidak dibuka langsung ke publik.
- [ ] **Anti-IDOR & Auth:** Query database menyaring kepemilikan (`client_id`/`vendor_id`), webhook diverifikasi *signature*-nya.
- [ ] **Kepatuhan Bisnis Polos/Branding:** `packaging_type` dan `packaging_asset_id` diteruskan hingga `Worksheet` Mitra dan dikunci wajib foto QC sebelum kirim.
- [ ] **Clean Build & Tests:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, serta `npm run check` semuanya lulus tanpa error/warning.

---

## 4. Panduan Efisiensi Token untuk Agen

1. **Jangan pernah membaca file > 200 baris secara penuh** kecuali benar-benar baru pertama kali menyusun/memverifikasi dokumen inti.
2. **Jangan menumpuk output log command yang panjang** ke dalam konteks; saring atau baca ringkasan error yang relevan.
3. **Prioritaskan `graphify query`** dibanding `grep` berulang di banyak direktori.
4. **Batch pembacaan & penulisan file independen secara paralel** dalam satu giliran tool call.
