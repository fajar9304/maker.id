---
name: ponytail
description: >-
  Enforce the Ponytail anti-bloat and zero-tech-debt coding discipline ("lazy senior developer" mindset).
  Activate before writing new features, refactoring modules, reviewing git diffs for over-engineering
  (ponytail-review), or auditing existing code and ponytail debt markers (ponytail-audit / ponytail-debt).
---

# Ponytail — Minimalist & Zero-Tech-Debt Skill (maker.id)

Filosofi inti: **"Kode terbaik adalah kode yang tidak perlu ditulis."** Tulis solusi paling sederhana, paling tipis, dan paling langsung yang memenuhi seluruh jaminan keamanan dan kebenaran `maker.id`.

## 1. The Decision Ladder (Wajib Diikuti Berurutan)

Sebelum membuat file baru, trait, wrapper, atau dependency baru, evaluasi anak tangga berikut dari nomor 1 ke nomor 6. Berhenti di anak tangga pertama yang menyelesaikan masalah secara aman:

1. **YAGNI (You Aren't Gonna Need It):** Apakah fitur/abstraksi ini diminta oleh `PRD.md` v1.1 (MVP)? Jika itu fitur Fase 2/3 (misal etalase `@kreator`), **jangan buat** sekarang.
2. **Standard Library:** Bisa diselesaikan dengan `std` Rust, SQL PostgreSQL, atau Web API standar browser? Pakai itu.
3. **Native Platform Feature:** Bisa ditangani oleh `CHECK` constraint Postgres, fitur bawaan `Axum` extractor, atau form action SvelteKit tanpa library ekstra? Pakai fitur bawaannya.
4. **Existing Dependencies:** Cek `Cargo.toml` / `package.json` yang sudah ada sebelum menambah paket baru.
5. **Inline / One-Liner:** Jika logika hanya dipakai di 1 tempat dan panjangnya <= 10 baris, jangan pecah menjadi modul/helper terpisah.
6. **Minimum Viable Code:** Tulis implementasi konkret langsung pada target tanpa abstraksi spekulatif.

## 2. Non-Negotiable Safeguards (Garis Merah yang Tidak Boleh Diringkas)

Kesederhanaan **tidak pernah** boleh mengorbankan:
- Validasi keamanan (`SVG` wajib lewat `usvg`/`resvg`, validasi *magic bytes*, anti-IDOR di SQL, verifikasi HMAC webhook).
- Penanganan error eksplisit di Rust (dilarang `.unwrap()` / `.expect()` di kode produksi).
- Integritas uang (`i64` IDR, *append-only double-entry ledger*, `idempotency_key`).
- Aksesibilitas form & semantic HTML di SvelteKit.

## 3. Penandaan Utang Teknis (`// ponytail:`)

Jika sebuah jalan pintas sadar diambil (hanya untuk hal non-kritis), wajib tulis tepat di baris di atasnya:
```rust
// ponytail: routing mitra masih manual via admin untuk MVP | trigger: saat jumlah mitra > 20
```

## 4. Tiga Mode Operasional

### Mode A: Build Mode (Saat Menulis Kode)
1. Baca konteks minimal via `graphify` (`graphify query`).
2. Lewati Decision Ladder; hindari trait/interface dengan hanya 1 implementasi, hindari DTO berlapis-lapis bila 1 struct `serde` cukup.
3. Tulis diff minimal + unit test terfokus.

### Mode B: Review Mode (`ponytail-review`)
Saat meninjau `git diff`:
1. Cari abstraksi dengan hanya 1 pemanggil (*single-use wrapper/trait*).
2. Cari dependency baru yang sebenarnya bisa diganti stdlib/SQL.
3. Cari kode spekulatif untuk kebutuhan masa depan yang belum ada di MVP.
4. Keluarkan daftar konkret kode yang dapat **dihapus** tanpa mengurangi keamanan atau fungsionalitas.

### Mode C: Debt & Bloat Audit (`ponytail-debt` / `ponytail-audit`)
1. Cari seluruh kemunculan `ponytail:` di repo; cek apakah kondisi `trigger`-nya sudah terpenuhi.
2. Cek `cargo clippy` / unused exports / file yang tidak terhubung di `graphify-out/GRAPH_REPORT.md`.
3. Laporkan daftar utang yang harus segera dilunasi atau kode mati yang siap dibersihkan.
