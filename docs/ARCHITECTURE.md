# Arsitektur Teknis — maker.id (MVP v1.1)

Dokumen ini menjadi acuan tunggal desain sistem **maker.id** untuk fase MVP (*Direct Custom-to-Order* + *Backstage Fulfillment* pada 2 kategori: **Knalpot Custom** dan **Merch/Grafir/Laser Custom**, dengan opsi kemasan **Polos** & **Branding**).

---

## 1. Struktur Monorepo Target

Struktur dibuat ramping (*Ponytail principle*: tidak memecah micro-crate berlebihan sebelum dibutuhkan).

```text
d:\Maker.ID\
├── AGENTS.md                         # Kontrak always-on untuk agent (hemat token)
├── PRD.md                            # Product Requirements Document v1.1 (terkunci)
├── .gitignore
├── .agents/
│   └── skills/
│       ├── ponytail/SKILL.md         # Disiplin anti-bloat & decision ladder
│       ├── rust-zero-mistake/SKILL.md
│       ├── svelte-studio-lean/SKILL.md
│       └── graph-context-ops/SKILL.md
├── docs/
│   ├── ARCHITECTURE.md               # Dokumen ini
│   ├── API_CONTRACT.md               # Kontrak REST API v1 + webhooks
│   ├── DATABASE_SCHEMA.sql           # DDL PostgreSQL 16+ (migrasi awal)
│   └── AGENT_SOP.md                  # SOP operasional pengembangan agent
├── backend/                          # Cargo workspace (Rust)
│   ├── Cargo.toml
│   └── crates/
│       ├── api/                      # Axum HTTP server, routes, auth, webhooks
│       ├── domain/                   # Pure business rules, state machine, ledger math
│       ├── db/                       # SQLx queries, migrations, postgres job queue
│       └── media-worker/             # usvg/resvg SVG sanitizer, image DPI, dxf bbox
└── frontend/                         # SvelteKit + Tailwind CSS + Konva.js Studio 2D
```

### Aturan Ketergantungan Antar-Crate
- `domain` tidak bergantung pada `api` maupun HTTP/SQLx; berisi *state machine* `ProductionTicket`, validasi skema `JSONB`, dan perhitungan uang `i64` (IDR).
- `db` menampung query terverifikasi `SQLx` dan implementasi tabel `ledger_entries` & `background_jobs`.
- `media-worker` mengisolasi pemrosesan CPU/memori untuk file desain (`SVG`, `DXF`, `PNG/JPG`, `PDF`) dan mengunggah hasil bersih ke Cloudflare R2.
- `api` menyatukan `domain`, `db`, `media-worker`, serta adapter tipis untuk I/O eksternal (**Xendit**, **Biteship**, **Cloudflare R2**, **WhatsApp Business API**).

---

## 2. Alur Request, Autentikasi & Anti-IDOR

1. **Edge & Transport:** Semua trafik masuk melalui **Cloudflare CDN & WAF** menuju reverse proxy -> server Rust `Axum`.
2. **Password & Session:**
   - Password di-hash menggunakan **Argon2id** (`argon2` crate) dengan salt acak per pengguna.
   - Login menerbitkan **Access Token (JWT HS256/EdDSA, TTL 15 menit)** dan **Refresh Token (opaque random 256-bit, TTL 30 hari)** yang disimpan hash-nya di `refresh_sessions` dan dikirim melalui cookie `HttpOnly; Secure; SameSite=Lax`.
3. **RBAC & Anti-IDOR:**
   - Tiga peran MVP: `client`, `vendor`, `admin`.
   - Middleware `AuthUser` mengekstrak `user_id` dan `role`.
   - Setiap query resource privat wajib mengikat kepemilikan langsung pada `WHERE` SQL (misal `WHERE id = $1 AND client_id = $2` atau `WHERE id = $1 AND vendor_id = $2`). Dilarang hanya mengambil row lalu mengecek kepemilikan di memori jika dapat difilter langsung di SQL.
4. **Rate Limiting:** Middleware `tower_governor` dipasang pada endpoint sensitif (`/auth/*`, `/designs/upload`, `/orders`, `/vendor/tickets/*/download-bundle`).

---

## 3. Native Media & Design Sanitizer Pipeline (Rust)

Keamanan dan keringanan pemrosesan file desain adalah keunggulan utama backend Rust:

```text
Upload Multipart -> Validasi Ukuran (<= 25 MB) & Magic Bytes
  ├── SVG  -> usvg::Tree::from_data (strip <script>, event handler, external href, batas node)
  │           -> resvg render ke preview WebP bersih (tanpa headless browser)
  ├── PNG/JPG -> crate `image` cek dimensi piksel & estimasi DPI (>= 300 DPI warning/gate)
  │              -> generate thumbnail WebP
  ├── DXF  -> crate `dxf` ekstrak bounding box (width_mm, height_mm) vs print_area_mm template
  └── PDF  -> validasi magic bytes `%PDF-` + batas halaman/ukuran
        ↓
Simpan File Asli ke R2 Bucket Privat (key: private/designs/{uuid}.{ext})
Simpan Preview WebP ke R2 Bucket Publik (key: public/previews/{uuid}.webp)
Catat sha256_hash & metadata ke tabel `design_assets`
```

### Aturan Isolasi & Proteksi HKI Desain
- Domain utama (`maker.id`) **tidak pernah** menyajikan file `SVG` mentah secara inline maupun langsung.
- Unduhan file sumber produksi untuk Mitra dilayani melalui subdomain terpisah (`files.maker.id`) via **R2 Presigned URL berumur 15 menit**, dengan header `Content-Disposition: attachment` dan `X-Content-Type-Options: nosniff`.
- Endpoint `/api/v1/vendor/tickets/:id/download-bundle` memverifikasi bahwa `vendor_id` pemohon adalah pemilik `production_tickets` dengan status aktif (`awaiting_vendor`, `proofing`, `in_production`, `qc_pending`, `ready_to_ship`) dan mencatat setiap unduhan ke `audit_logs`.

---

## 4. Double-Entry Append-Only Escrow Ledger

Seluruh pergerakan uang menggunakan tipe `BIGINT` (`i64` di Rust) dalam satuan **Rupiah penuh (IDR)**. **Penggunaan `f32`/`f64` dilarang keras.**

### 4.1 Akun Sistem (`ledger_accounts`)
| Kode Akun | Tipe | Fungsi |
| :--- | :--- | :--- |
| `asset:xendit_clearing` | Asset | Dana masuk dari payment gateway Xendit sebelum penyelesaian. |
| `liability:escrow_hold` | Liability | Dana pesanan klien yang sedang ditahan selama proses proofing/produksi/pengiriman. |
| `payable:vendor:<vendor_id>` | Liability | Hak Mitra (`vendor_cost_idr` + penggantian ongkir bila ditanggung Mitra) yang siap/sudah dicairkan. |
| `payable:shipping` | Liability | Alokasi biaya ongkir reguler/kargo dan packing kayu. |
| `revenue:platform_margin` | Revenue | Selisih harga jual katalog terhadap harga modal Mitra + add-on kemasan branding. |

### 4.2 Invariant Wajib
1. Setiap mutasi keuangan membentuk 1 `tx_group_id` yang terdiri dari minimal 2 baris di `ledger_entries` dengan syarat mutlak: `SUM(debit) == SUM(credit)`.
2. Tabel `ledger_entries` bersifat **append-only** (dilindungi trigger PostgreSQL yang menolak `UPDATE` dan `DELETE`). Koreksi hanya boleh melalui entri pembalik (*reversal entry*).
3. Setiap pemanggilan mutasi atau webhook wajib membawa `idempotency_key` unik yang disimpan di `orders` atau `ledger_entries` untuk menjamin **0 kasus *double-charge* maupun *double-payout***.
4. Pekerjaan terjadwal harian (*cron/background job*) membandingkan ringkasan mutasi `ledger_entries` terhadap laporan penyelesaian Xendit.

---

## 5. Skema `JSONB` Spesifikasi Produk & Kemasan (2 Kategori MVP)

Untuk menghindari ledakan kolom/tabel namun tetap tervalidasi ketat oleh Rust (`serde` + validator `domain`), kedua kategori MVP memakai struktur `JSONB` yang terdefinisi:

### 5.1 Kategori `exhaust` (Knalpot Custom)
- **`product_templates.specs_schema`:** Mendefinisikan opsi yang tersedia pada template (pilihan material, rentang diameter inlet, opsi karakter suara, apakah mendukung grafir logo silincer).
- **`order_items.custom_brief`:**
```json
{
  "vehicle_brand": "Yamaha",
  "vehicle_model": "NMAX 155",
  "vehicle_year": 2023,
  "engine_cc": 155,
  "system_type": "full_system",
  "material": "stainless_304",
  "inlet_mm": 50,
  "sound_profile": "bass_adem",
  "db_killer": true,
  "exhaust_usage": "daily_street",
  "engraving_text": "NMAX GARAGE 07",
  "notes": "Leher model kolong standar"
}
```

### 5.2 Kategori `engraving` (Merch & Grafir/Laser Custom)
- **`product_templates.specs_schema`:** Material dasar (`andesite_stone`, `marble`, `teak_wood`, `stainless_steel`, `acrylic`), dimensi fisik (`width_mm`, `height_mm`, `thickness_mm`), metode mesin (`fiber_laser`, `co2_laser`, `sandblast_cnc`), dan `print_area_mm` (`x_mm`, `y_mm`, `w_mm`, `h_mm`).
- **`order_items.custom_brief`:**
```json
{
  "material_variant": "batu_andesit_hitam_doff",
  "engraving_method": "co2_laser",
  "placement": {
    "x_mm": 25.0,
    "y_mm": 18.5,
    "width_mm": 100.0,
    "height_mm": 60.0,
    "rotation_deg": 0.0
  },
  "engraving_text": "Juara 1 Touring Nusantara 2026",
  "font_family": "Montserrat-Bold",
  "notes": "Grafir agak dalam agar kontras"
}
```

### 5.3 Opsi Kemasan (`packaging_type` pada `order_items`)
- `plain`: Kardus/bungkus polos netral tanpa stiker atau logo apa pun.
- `maker_branded`: Kemasan standar bermerek `maker.id`.
- `custom_branded`: Kemasan polos + stiker segel/kartu sisipan dari `packaging_asset_id` milik klien (disertakan di paket produksi Mitra dan wajib difoto pada tahap QC).

---

## 6. Adapter Integrasi Eksternal

| Layanan | Peran di MVP | Aturan Integrasi |
| :--- | :--- | :--- |
| **Xendit** | Pembayaran QRIS/VA/E-Wallet & *Disbursement* payout Mitra. | Verifikasi `x-callback-token` pada webhook + konfirmasi balik via GET invoice API sebelum update `orders.payment_status`. |
| **Biteship** | Cek ongkir reguler & **Kargo** (JTR, J&T Cargo), cetak resi/pickup, tracking. | Simpan berat akurat (`weight_gram`) + dimensi paket; tambahkan logika wajib *packing kayu* bila `requires_wood_crating = true`. |
| **Cloudflare R2** | Penyimpanan media publik & file desain/KYC privat. | Gunakan crate `aws-sdk-s3` dengan endpoint R2; URL privat selalu *presigned* maksimal 15 menit. |
| **WhatsApp Business API** *(Fase 2 / P1)* | Notifikasi instan ke Mitra & Klien. | Dipicu melalui tabel `background_jobs` agar tidak memblokir respons HTTP utama. |

---

## 7. Kesiapan Ekspansi Fase 3 (Creator Marketplace)

Saat **Creator Storefront (`maker.id/@kreator`)** diaktifkan di Fase 3:
- Tabel `product_templates`, `template_vendor_mappings`, `design_assets`, `production_tickets`, dan `ledger_entries` **tidak perlu diubah secara destruktif**.
- Cukup menambah entitas `creator_profiles` dan `creator_storefront_items` (menautkan `template_id` + `design_asset_id` + `creator_margin_idr`), serta menambah akun `payable:creator:<creator_id>` pada `ledger_accounts` dan mengaktifkan split payout Xendit XenPlatform.
