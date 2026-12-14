# Product Requirements Document (PRD): maker.id

| Atribut | Detail |
| :--- | :--- |
| **Nama Produk** | **maker.id** |
| **Versi Dokumen** | `1.1 (Scope MVP & Tech Stack Terkunci)` |
| **Tanggal** | `2026-12-09` |
| **Status** | `Terkunci — Siap Masuk Desain Teknis & Implementasi MVP` |
| **Fokus MVP** | `Custom Order & Backstage Fulfillment (Knalpot Custom + Merch/Grafir Custom)` |
| **Bahasa & Target Pasar** | Indonesia (B2C, Komunitas & B2B Custom Manufacturing) |

---

## 1. Ringkasan Eksekutif & Visi Produk

### 1.1 Visi & Ruang Lingkup MVP (Fase 1)
**maker.id** adalah platform **Custom Craft & Make-on-Demand** yang menghubungkan klien (individu, komunitas, maupun brand) dengan pengrajin dan workshop manufaktur spesialis di Indonesia — khususnya **pengrajin knalpot custom** serta **jasa grafir/laser batu alam, marmer, kayu, logam, dan akrilik**.

Pada **Fase MVP**, **maker.id** difokuskan 100% pada pengalaman **pemesanan custom langsung (*Direct Custom-to-Order*) dengan produksi oleh Mitra/Vendor di belakang layar (*Backstage Fulfillment*)**:
1. Klien dapat memesan **Knalpot Custom** sesuai spesifikasi motor, material, karakter suara, serta opsional grafir logo sendiri.
2. Klien dapat memesan **Merchandise & Produk Grafir/Laser Custom** (satuan maupun partai kecil) dengan mengunggah desain sendiri di *Custom Design Studio 2D*.
3. Klien dapat memilih standar kemasan **Polos** (*unbranded*) atau **Branding** (bermerek `maker.id` atau *custom branding* logo klien sendiri).
4. Di belakang layar, sistem menerbitkan *Production Ticket* ke Mitra/Vendor terverifikasi yang mengerjakan produksi, *digital proofing*, QC foto/video, pengemasan, dan pengiriman.

### 1.2 Di Luar Cakupan MVP (Fase Lanjutan)
Untuk menjaga kecepatan rilis, kualitas alur produksi, dan fokus operasional awal:
- **Marketplace Publik / Etalase Penjualan Kembali (`maker.id/@kreator`) TIDAK masuk dalam MVP.** Di MVP, pengguna belum dapat membuka toko publik untuk memasarkan atau menjual kembali desainnya ke pembeli lain.
- Fitur *Creator Storefront* dan *Split Margin Payout* dirancang sebagai **Fase 3 (Ekspansi)** di atas fondasi *Product Template*, *Design Asset*, dan *Backstage Production Ticket* yang sudah dibangun sejak MVP.

### 1.3 Catatan Referensi Arsitektur
Repository referensi `https://github.com/tameemahamed/multi-vendor-marketplace` saat ini tidak dapat ditemukan secara publik (kemungkinan bersifat *private*, dihapus, atau berganti nama). Oleh karena itu, arsitektur **maker.id** mengadaptasi pola **Managed Custom Order + Backstage Multi-Vendor Fulfillment + Double-Entry Escrow Ledger**, yang jauh lebih tepat untuk alur produksi custom sebelum nantinya diekspansi ke *marketplace* penuh.

---

## 2. Target Pengguna & Peran (Personas & RBAC)

### 2.1 Peran Aktif pada MVP

| Peran (Role) | Deskripsi & Contoh Pengguna | Kebutuhan Utama | Pain Points yang Diselesaikan |
| :--- | :--- | :--- | :--- |
| **Klien / Pemesan (Customer / Brand Buyer)** | Pengendara motor/mobil pencari knalpot custom, pembeli hadiah/plakat grafir batu, atau komunitas/brand yang ingin memproduksi merch custom (polos atau branding). | Form spesifikasi jelas, *Design Studio 2D* yang mudah, pilihan kemasan polos/branding, *digital proofing* sebelum produksi, dan pembayaran aman (*escrow*). | Takut salah *fitting* motor, hasil grafir melenceng dari ekspektasi, sulit mencari pengrajin terpercaya, risiko penipuan transfer langsung, dan barang pecah saat kirim. |
| **Mitra / Vendor / Pengrajin (Backstage Partner)** | Bengkel knalpot custom, workshop laser CO2/fiber, pengrajin grafir batu alam/marmer/kayu. Beroperasi di belakang layar menerima tiket kerja. | Antrean order terstruktur, file desain siap mesin (`SVG/DXF`), instruksi spesifikasi & kemasan yang jelas dalam satu lembar kerja, kepastian dana tertahan di *escrow* sebelum potong bahan. | Revisi mendadak lewat WhatsApp setelah bahan dipotong, file gambar klien buram, pembatalan sepihak, serta tidak sempat mengurus pemasaran digital. |
| **Admin Platform (`maker.id` Ops)** | Tim kurasi katalog, verifikasi Mitra, operasional *routing* tiket, keuangan, dan mediasi sengketa. | Manajemen template produk & *mapping* harga modal Mitra, dashboard KYC Mitra, kontrol *escrow/payout*, dan panel resolusi *dispute* berbasis bukti QC. | Sulit melacak progres workshop dan menyelesaikan sengketa tanpa catatan *proofing* dan bukti foto/video sebelum pengiriman. |

### 2.2 Peran Pasca-MVP `[Fase 3 — Ekspansi]`
- **Kreator / Seller Etalase (`maker.id/@kreator`):** Pengguna yang menerbitkan desain merch mereka ke etalase publik untuk dijual kembali ke konsumen lain dengan sistem pembagian margin otomatis.

---

## 3. Model Bisnis & Alur Pemesanan Inti (MVP)

### 3.1 Dua Alur Pemesanan Utama MVP (Backstage Fulfillment)

1. **Alur A — Knalpot Custom (`Brief-to-Order`)**
   - Klien memilih template knalpot custom (misal: *Slip-On Stainless*, *Full System Competition*, *Custom Leheran + Silincer*).
   - Klien mengisi **Form Brief Teknis** (merk/tipe/tahun motor, cc, material, karakter suara *adem/bass/garing*, diameter inlet, serta opsional teks/logo grafir laser pada silincer).
   - Klien memilih opsi kemasan (**Polos** atau **Branding**) dan menyelesaikan pembayaran ke **Escrow**.
   - Sistem/Admin menerbitkan **Production Ticket** ke Mitra bengkel knalpot yang sesuai -> Mitra wajib mengunggah **Digital Proofing** (sketsa/mockup ukuran & posisi grafir) -> Klien klik **Approve Proofing** -> Mitra memproduksi -> Mitra wajib mengunggah **Foto/Video QC** -> Kemas sesuai instruksi (**Polos/Branding**) & Kirim -> Dana dicairkan ke Mitra.

2. **Alur B — Merch & Grafir/Laser Custom (`Studio-to-Order`)**
   - Klien memilih *Base Product* (misal: Plakat Batu Andesit, Tatakan Marmer, Gantungan Kunci Logam Grafir, Tumbler Laser Fiber, Akrilik/Kayu Custom).
   - Klien mengunggah file desain (`SVG`, `DXF`, `PDF`, `PNG >= 300 DPI`) atau menambahkan teks langsung di **Custom Design Studio 2D** untuk mengatur posisi/skala pada area grafir.
   - Klien memilih kuantitas (satuan maupun partai kecil), memilih opsi kemasan (**Polos** atau **Branding**), lalu membayar ke **Escrow**.
   - Sistem menerbitkan **Production Ticket** ke Mitra workshop grafir/laser di belakang layar (langsung masuk tahap produksi jika desain studio sudah final, atau melalui tahap **Proofing** bila ada catatan khusus) -> Mitra memproduksi -> **Wajib Upload Foto/Video QC** -> Kemas (**Polos/Branding**) & Kirim -> Dana dicairkan ke Mitra.

### 3.2 Diagram Alur Transaksi MVP & Backstage Fulfillment

```mermaid
sequenceDiagram
    autonumber
    actor K as "Klien / Pemesan"
    participant P as "Platform maker.id"
    participant E as "Escrow & Ledger"
    actor M as "Mitra / Vendor (Backstage)"

    K->>P: "Pilih Template (Knalpot / Merch) + Isi Brief / Desain Studio + Kemasan (Polos/Branding)"
    K->>P: "Checkout & Bayar Total (Produk + Kemasan + Ongkir + Packing Kayu)"
    P->>E: "Hold Dana di Escrow"
    P->>M: "Terbitkan Production Ticket (File Vector + Worksheet + Instruksi Kemasan)"
    opt "Perlu Proofing (Knalpot / Brief Khusus)"
        M->>P: "Upload Digital Proofing (Maks 2x Revisi)"
        K->>P: "Klik Approve Proofing"
    end
    M->>P: "Produksi Selesai & Wajib Upload Foto/Video QC"
    M->>K: "Kemas (Polos / Branding) & Kirim Paket via Kurir/Kargo"
    K->>P: "Konfirmasi Barang Diterima (atau Auto-Complete H+3)"
    E->>M: "Cairkan Harga Modal Mitra + Penggantian Ongkir"
    E->>P: "Catat Margin / Platform Fee maker.id"
```

### 3.3 State Machine Production Ticket (MVP)

```mermaid
flowchart LR
    A["Menunggu Konfirmasi Mitra"] -->|"Butuh Proofing (Knalpot / Brief Khusus)"| B["Proofing & Revisi (Maks 2x)"]
    A -->|"Studio-to-Order (Desain Final)"| C["Dalam Produksi"]
    B -->|"Klien Approve Proofing"| C
    C --> D["QC Wajib Foto/Video"]
    D --> E["Pengemasan (Polos / Branding) & Siap Kirim"]
    E --> F["Dikirim (Tracking Kurir/Kargo)"]
    F -->|"Konfirmasi Terima / Auto H+3"| G["Selesai & Payout Mitra"]
    F -->|"Komplain + Video Unboxing"| H["Sengketa / Mediasi Admin"]
    H -->|"Remake Disetujui"| C
    H -->|"Refund Disetujui"| I["Dibatalkan & Refund Escrow"]
```

### 3.4 Strategi Monetisasi MVP
- **Margin / Komisi Produksi:** Selisih harga jual terkurasi di katalog `maker.id` terhadap harga modal Mitra (atau komisi persentase tetap per kategori: misal 8%–15% untuk custom unit dan berjenjang turun pada pemesanan kuantitas banyak).
- **Add-on Kemasan Branding:** Biaya tambahan transparan apabila klien memilih kemasan **Custom Branding** (cetak stiker logo klien / *thank-you card* / kotak berlogo) dibanding kemasan **Polos** standar.
- **Payment Pass-Through:** Biaya payment gateway (QRIS/VA/E-Wallet) ditampilkan transparan saat checkout.
- **Layanan Tambahan (Fase Growth):** Jasa *Vectorization* (ubah sketsa/JPG buram klien menjadi `SVG/DXF` siap laser) serta pengemasan **Packing Kayu** terstandar.

---

## 4. Persyaratan Fungsional (Functional Requirements — MoSCoW)

| Kode | Modul & Fitur Utama | Deskripsi Detail | Prioritas |
| :--- | :--- | :--- | :--- |
| **FR-01** | **Autentikasi & Onboarding/KYC Mitra** | Registrasi Klien via email/OTP, profil alamat pengiriman. Pendaftaran Mitra wajib KYC (KTP/NPWP, foto workshop & mesin las/CNC/laser, sampel hasil kerja, rekening bank terverifikasi). | `P0 - MVP` |
| **FR-02** | **Katalog Template Custom (2 Kategori)** | Halaman pemesanan terkurasi untuk **Knalpot Custom** (filter merk/tipe motor, cc, material, karakter suara) dan **Merch/Grafir/Laser Custom** (filter material batu/marmer/kayu/logam/akrilik, ukuran, metode grafir). | `P0 - MVP` |
| **FR-03** | **Custom Design Studio 2D** | Unggah desain (`SVG`, `DXF`, `PDF`, `PNG >= 300 DPI`) atau tambah teks grafir langsung di web. Validasi otomatis resolusi/DPI/dimensi, sanitasi file aman, kanvas 2D interaktif (*drag, scale, rotate* di atas *template*), dan kalkulator harga real-time (termasuk diskon kuantitas). | `P0 - MVP` |
| **FR-04** | **Custom Brief, Digital Proofing & Approval** | Form brief dinamis per kategori, chat order yang menempel pada *Production Ticket*, pengunggahan **Digital Proofing** oleh Mitra (batas maks 2x revisi gratis), serta tombol **Approve Proofing** wajib sebelum produksi dimulai. | `P0 - MVP` |
| **FR-05** | **Opsi Kemasan Polos & Branding** | Klien memilih saat konfigurasi/checkout: **(1) Polos** (kardus/bungkus netral tanpa merek), **(2) Branding `maker.id`** (kemasan/stiker standar `maker.id`), atau **(3) Custom Branding Klien** (unggah logo untuk stiker segel/kartu sisipan). Instruksi kemasan otomatis tercetak di *worksheet* Mitra. | `P0 - MVP` |
| **FR-06** | **Portal Mitra / Vendor (Backstage)** | Kelola harga modal per template, kapasitas harian & SLA, papan antrean tiket (*Kanban*), unduh paket produksi (*file vector siap mesin + worksheet PDF spesifikasi & instruksi kemasan + label resi*), dan **wajib upload foto/video QC** sebelum dapat menginput resi. | `P0 - MVP` |
| **FR-07** | **Checkout, Logistik Kargo, Packing Kayu & Escrow** | Pembayaran QRIS/VA/E-Wallet via Xendit, estimasi ongkir reguler dan **Kargo** (krusial untuk knalpot & batu alam berat) via Biteship, opsi wajib **Packing Kayu + Asuransi** untuk material pecah belah/berat, serta pelepasan dana *escrow* ke Mitra setelah barang diterima. | `P0 - MVP` |
| **FR-08** | **QC, Kebijakan Retur Custom & Sengketa** | Barang custom yang telah melewati *Approve Proofing* atau desain final studio **tidak dapat diretur karena berubah pikiran**. Klaim *remake/refund* hanya berlaku untuk cacat produksi, hasil melenceng dari proofing, salah *fitting* motor (jika sesuai brief), atau pecah di jalan — diverifikasi dengan membandingkan **Foto/Video QC Mitra** vs **Video Unboxing Klien**. | `P0 - MVP` |
| **FR-09** | **Admin & Operations Panel** | Pengelolaan template produk & *mapping* harga modal Mitra, persetujuan KYC Mitra, *routing* tiket produksi (manual/semi-otomatis), pengawasan arus kas *escrow* & payout, moderasi HKI/SARA/legalitas knalpot, dan mediasi *dispute*. | `P0 - MVP` |
| **FR-10** | **Notifikasi WhatsApp Business API** | Notifikasi instan ke WhatsApp Mitra (order baru, revisi proofing, pengingat SLA) dan ke WhatsApp Klien (proofing siap disetujui, foto QC selesai, nomor resi). | `P1 - Growth` |
| **FR-11** | **Harga Grosir/Komunitas, Smart Routing & Vectorization** | Skema harga bertingkat (*tiered pricing*) untuk pesanan komunitas/korporat, *smart routing* otomatis memilih Mitra terdekat/kapasitas kosong, dan layanan tambah jasa *Vectorization*. | `P1 - Growth` |
| **FR-12** | **Creator Marketplace & Etalase Publik (`maker.id/@kreator`)** | Fitur lanjutan pasca-MVP: klien/kreator dapat menekan tombol *Publish to Storefront* untuk menjual desain merch mereka ke publik lengkap dengan pengaturan margin dan *Split Payout*. | `P2 - Fase 3` |
| **FR-13** | **Preview 3D/AR Ringan & Auto-Vectorize** | Visualisasi 3D sederhana untuk produk knalpot/plakat batu dan konversi otomatis bitmap ke vector. | `P2 - Scale` |

---

## 5. Keputusan Arsitektur & Tech Stack (Terkunci)

Karena seluruh pengembangan sistem ditangani langsung oleh **Antigravity**, tidak ada hambatan kurva belajar dalam adopsi teknologi. Oleh karena itu, arsitektur dikunci pada kombinasi stack yang paling optimal untuk **keamanan, kemudahan pemeliharaan jangka panjang, dan keringanan infrastruktur**:

### 5.1 Pemetaan Stack terhadap 3 Pilar Utama

| Lapisan Sistem | Teknologi Terpilih (Terkunci) | Alasan Keamanan, Kemudahan & Keringanan |
| :--- | :--- | :--- |
| **Backend Core, Escrow & File Processing** | **Rust (`Axum` + `Tokio` + `SQLx`)** | **Keamanan & Keringanan Maksimal:** Memory-safe, *compile-time SQL verification* via `SQLx` (anti SQL injection), *type-safe state machine*, aritmetika uang wajib `i64` (IDR) / `rust_decimal` (bebas bug floating-point), binary tunggal ~20–35 MB dengan konsumsi RAM super hemat dan tanpa *Garbage Collector*. |
| **Pemrosesan File Desain Native** | **`usvg` + `resvg`, `image`, `dxf`** (Crates Rust) | **Aman & Ringan:** Sanitasi `SVG` dari payload XSS/XXE dan render preview `WebP/PNG` langsung di Rust **tanpa perlu headless browser**. Validasi DPI raster dan pengecekan *bounding box* file CAD `DXF` berjalan cepat di memori terisolasi. |
| **Frontend & Custom Design Studio 2D** | **SvelteKit + Tailwind CSS + Konva.js** | **Kemudahan & Keringanan Client:** Kode UI bersih dan mudah dirawat, *bundle* JS jauh lebih kecil dibanding framework berat sehingga kencang di HP kelas menengah/jaringan 4G Indonesia, SSR optimal untuk SEO halaman layanan, serta **Konva.js** yang matang untuk kanvas 2D studio. |
| **Database & Job Queue MVP** | **PostgreSQL 16+** | **ACID & Ringkas:** Konsistensi transaksi mutlak untuk *double-entry ledger* escrow, kolom `JSONB` untuk skema spesifikasi dinamis (knalpot vs grafir batu), `pg_trgm` untuk pencarian teks, serta job queue berbasis Postgres (`Apalis`/tabel transaksional) agar MVP tidak perlu mengelola broker tambahan. |
| **Object Storage** | **Cloudflare R2** | **Hemat Biaya & Aman:** Kompatibel S3 (`aws-sdk-s3` di Rust) dengan **nol biaya egress**. Bucket publik (thumbnail ter-watermark, template) dipisahkan dari bucket privat (file desain sumber klien, asset custom branding, dokumen KYC). |
| **Integrasi Ekosistem Indonesia** | **Xendit, Biteship, WhatsApp Business API** | **Siap Pakai Lokal:** Xendit (QRIS/VA/E-Wallet + disbursement payout ke Mitra, siap ditingkatkan ke *XenPlatform* di Fase 3), Biteship (agregator kurir reguler + **Kargo** JTR/J&T Cargo), dan WA Business API agar pengrajin bengkel merespons cepat. |
| **Search & Cache (Fase Growth/Scale)** | **Meilisearch** (ditulis di Rust) & **Valkey** | Ditambahkan hanya ketika katalog template atau trafik mencapai skala ribuan item/menit. |
| **Deployment & Proteksi Edge** | **Docker (`debian-slim`/`distroless`) + Cloudflare CDN/WAF** | Berjalan ringan di 1–2 VPS regional Jakarta/Singapura dengan biaya bulanan awal sangat rendah. |

### 5.2 Diagram Arsitektur Sistem MVP

```mermaid
flowchart TD
    User["Klien / Mitra / Admin (Browser & Mobile)"] -->|"HTTPS + WAF"| CF["Cloudflare CDN & WAF"]
    CF -->|"SSR & Studio UI"| FE["SvelteKit Web + Konva.js Studio 2D"]
    CF -->|"REST / JSON API"| API["Rust Backend Core (Axum + Tokio + SQLx)"]

    API -->|"ACID, Ledger & Job Queue"| PG[("PostgreSQL 16+")]
    API -->|"S3 Presigned URL"| R2[("Cloudflare R2 (Public & Private Buckets)")]
    API -->|"SVG/DXF/Image Sanitizer"| WORKER["Rust Media Worker (usvg/resvg, image, dxf)"]
    WORKER --> R2
    WORKER --> PG

    API -->|"Pembayaran & Payout Mitra"| XENDIT["Xendit Payment & Disbursement"]
    API -->|"Ongkir Reguler & Kargo"| BITESHIP["Biteship Logistics API"]
    API -->|"Notifikasi Order, Proofing & SLA"| WA["WhatsApp Business API & Email"]
```

---

## 6. Keamanan & Kepatuhan (Security-by-Design)

### 6.1 Keamanan File Desain & Proteksi HKI Klien
1. **Sanitasi `SVG` Anti-XSS & XXE:** File `SVG` yang diunggah klien **tidak pernah dirender langsung** di domain utama `maker.id`. Setiap file diparsing oleh `usvg`/`resvg` di Rust untuk membuang skrip berbahaya, *event handler* (`onload`/`onclick`), dan referensi eksternal, lalu dirender menjadi `WebP/PNG` bersih untuk pratinjau.
2. **Validasi Ketat Upload:** Pengecekan *magic bytes* file, batas ukuran maksimum (maks 25 MB), serta pembatasan kompleksitas node/kurva untuk mencegah *XML/Zip bomb* dan *DoS*.
3. **Isolasi Domain Download:** Unduhan file produksi oleh Mitra dilayani lewat subdomain terpisah (`files.maker.id`) dengan header `Content-Disposition: attachment` dan `X-Content-Type-Options: nosniff`.
4. **Akses Terbatas File Sumber:** File asli desain klien maupun aset *custom branding* disimpan di bucket privat R2 dan hanya dapat diunduh lewat **Presigned URL berumur 15 menit** oleh **Mitra pemilik `Production Ticket` aktif**, lengkap dengan catatan audit log.

### 6.2 Keamanan Finansial & Escrow
1. **Double-Entry Append-Only Ledger:** Seluruh pergerakan dana (pembayaran klien, dana tertahan *escrow*, biaya packing/ongkir, payout ke Mitra, margin platform) dicatat sebagai jurnal debit/kredit *append-only* yang tidak dapat dimodifikasi atau dihapus.
2. **Idempotency Key:** Setiap transaksi checkout, webhook pembayaran, dan eksekusi *payout* wajib menyertakan `idempotency_key` unik untuk mencegah *double-charge* maupun *double-payout*.
3. **Verifikasi Webhook & Rekonsiliasi:** Setiap callback dari Xendit dan Biteship diverifikasi HMAC *signature*-nya dan dikonfirmasi ulang melalui API *server-to-server*, disertai rekonsiliasi otomatis harian.

### 6.3 Autentikasi, Otorisasi & Kepatuhan Indonesia
1. **Auth Modern:** Password di-hash menggunakan **Argon2id**; sesi memakai access token pendek + refresh token di cookie `HttpOnly`, `Secure`, `SameSite=Lax`.
2. **Anti-IDOR & Rate Limiting:** Validasi kepemilikan `user_id`/`vendor_id` di level query SQL pada setiap endpoint, serta proteksi *rate limit* menggunakan `tower_governor`.
3. **UU PDP & Moderasi Konten:** Enkripsi tingkat aplikasi untuk NIK/NPWP/rekening KYC Mitra; penyamaran kontak langsung klien/Mitra sebelum pesanan selesai; mekanisme *Takedown* pelanggaran HKI/SARA; serta disclaimer & klasifikasi jelas untuk produk knalpot standar harian vs kompetisi.

---

## 7. Rancangan Data Inti (Konseptual & Siap Ekspansi)

Skema inti dirancang ramping untuk MVP namun tetap memiliki *extension point* yang bersih apabila modul **Creator Marketplace (Fase 3)** diaktifkan kelak.

| Entitas / Tabel | Peran & Kolom Kunci |
| :--- | :--- |
| `users` | Akun pengguna (`id`, `email`, `phone`, `password_hash`, `role` [`client`/`vendor`/`admin`], `is_verified`). |
| `vendor_profiles` | Profil workshop Mitra (`id`, `user_id`, `shop_name`, `city`, `capabilities` JSONB, `kyc_status`, `bank_account_encrypted`, `daily_capacity`). |
| `product_templates` | Katalog template custom (`id`, `category` [`exhaust`/`engraving`], `name`, `slug`, `specs_schema` JSONB, `print_area_mm` JSONB, `retail_price_idr`, `requires_wood_crating`, `is_active`). |
| `template_vendor_mappings` | Pemetaan template ke Mitra pelaksana (`id`, `template_id`, `vendor_id`, `vendor_cost_idr`, `sla_days`, `is_available`). |
| `design_assets` | Aset desain klien ter-sanitasi (`id`, `owner_user_id`, `purpose` [`engraving`/`custom_packaging`], `private_r2_key`, `preview_webp_url`, `file_format`, `dpi`, `dimensions_mm`, `sha256_hash`). |
| `orders` | Transaksi pembayaran klien (`id`, `client_id`, `subtotal_idr`, `packaging_fee_idr`, `shipping_idr`, `wood_crating_idr`, `total_idr`, `payment_status`, `xendit_invoice_id`, `idempotency_key`). |
| `order_items` | Item dalam pesanan (`id`, `order_id`, `template_id`, `qty`, `unit_price_idr`, `design_asset_id`, `packaging_type` [`plain`/`maker_branded`/`custom_branded`], `packaging_asset_id`, `custom_brief` JSONB). |
| `production_tickets` | Tiket kerja backstage untuk Mitra (`id`, `order_item_id`, `vendor_id`, `status`, `qc_media_urls` JSONB, `shipping_courier`, `tracking_number`, `sla_deadline`). |
| `proofing_revisions` | Riwayat proofing & persetujuan klien (`id`, `ticket_id`, `revision_no`, `mockup_url`, `notes`, `client_approved_at`). |
| `ledger_entries` | Jurnal keuangan *double-entry* (`id`, `tx_group_id`, `account_id`, `entry_type` [`debit`/`credit`], `amount_idr`, `reference_type`, `reference_id`, `created_at`). |
| `disputes` | Komplain & mediasi admin (`id`, `ticket_id`, `opened_by`, `reason`, `client_unboxing_video_url`, `admin_resolution`, `resolved_at`). |

> [!NOTE]
> **Kesiapan Ekspansi Fase 3:** Untuk membuka fitur *Creator Marketplace* di masa depan, sistem cukup menambahkan tabel `creator_profiles` dan `creator_storefront_items` yang merujuk pada `product_templates` dan `design_assets` yang sudah ada — tanpa merombak tabel order, tiket produksi, maupun ledger MVP.

---

## 8. Persyaratan Non-Fungsional (NFR) & Metrik Keberhasilan (KPI)

### 8.1 Persyaratan Non-Fungsionalha
- **Performa API:** Latensi p95 endpoint katalog & checkout **< 100 ms**; proses sanitasi & render preview `SVG` **< 1.5 detik**.
- **Keringanan Web Client:** *Largest Contentful Paint* (LCP) **< 2.0 detik** pada simulasi jaringan 4G standar Indonesia.
- **Efisiensi Infrastruktur:** Backend Rust berjalan stabil dengan pemakaian RAM **<= 256–512 MB** pada beban ribuan pengguna aktif harian.
- **Integritas Finansial:** Ketersediaan layanan **>= 99.5%**, **0** kasus *double-payout*, dan **100%** konsistensi saldo *ledger*.

### 8.2 Metrik Keberhasilan (KPI 3–6 Bulan Pertama Pasca-MVP)
1. **Kedalaman Supply & Katalog:** Minimal **20–30 Mitra terverifikasi** (kombinasi bengkel knalpot & workshop grafir batu/laser) serta **20–40 template produk custom aktif** di kedua kategori.
2. **Kualitas Eksekusi Produksi:** *On-Time SLA Fulfillment Rate* **>= 90%**; *Defect / Dispute Rate* **< 3%** dari total pesanan selesai.
3. **Adopsi & Kemasan:** *Repeat Order Rate* klien **>= 20%** dalam 90 hari; adopsi opsi **Branding** (terutama pada order partai kecil/komunitas) **>= 30%**.

---

## 9. Roadmap Pengembangan Bertahap

### Fase 1 — MVP: Custom Order 2 Kategori & Backstage Fulfillment
- Autentikasi, KYC Mitra, dan Admin Operations Panel.
- Katalog 2 kategori MVP: **Knalpot Custom** (form spek motor dinamis) & **Merch/Grafir/Laser Custom**.
- **Custom Design Studio 2D** (upload `SVG/DXF/PDF/PNG`, sanitasi native Rust, placement 2D, kalkulator harga & kuantitas).
- Alur **Opsi Kemasan Polos & Branding** (*plain*, `maker.id`, dan *custom logo klien*).
- *Digital Proofing* (maks 2x revisi) + Portal Mitra Kanban + wajib Foto/Video QC + Logistik Reguler/Kargo & Packing Kayu (Biteship) + Escrow Xendit.

### Fase 2 — Growth: Otomatisasi & Skala Operasional
- Integrasi **WhatsApp Business API** otomatis (notifikasi order, link persetujuan proofing, peringatan SLA).
- Harga bertingkat grosir/komunitas, *Smart Vendor Routing* otomatis (berdasarkan lokasi/kapasitas bengkel), dan layanan tambah *Vectorization*.
- Pencarian cerdas *typo-tolerant* dengan **Meilisearch**.

### Fase 3 — Ekspansi: Creator Marketplace (`maker.id/@kreator`)
- Aktivasi etalase publik bagi klien/kreator untuk menjual kembali desain merchandise mereka (`maker.id/@handle`).
- *Split Margin Escrow* (otomatis membagi Harga Modal ke Mitra, Margin ke Kreator, dan Platform Fee ke `maker.id` melalui Xendit XenPlatform).
- Penambahan **Valkey** untuk caching performa tinggi serta preview 3D ringan.

---

## 10. Risiko Bisnis & Teknis + Strategi Mitigasi

| Kategori | Risiko | Dampak | Strategi Mitigasi |
| :--- | :--- | :--- | :--- |
| **Bisnis** | **Disintermediasi** (Klien & Mitra bertransaksi langsung di luar platform). | Hilangnya margin/komisi platform. | Samarkan identitas/kontak workshop di fase pemesanan & *worksheet*, lindungi transaksi dengan **Escrow** serta tarif ongkir kargo korporat yang lebih hemat di dalam platform. |
| **Operasional** | **Variasi Material Alam & Fitting Motor** (serat/warna batu alam bervariasi; knalpot meleset dudukannya). | Komplain & retur tinggi. | Tampilkan *disclaimer* toleransi material alam di katalog, wajibkan detail merk/cc/tahun motor pada form brief, dan wajibkan **Foto/Video QC** sebelum dikirim. |
| **Operasional** | **Kesalahan Pengemasan Polos vs Branding** oleh Mitra di lapangan. | Klien yang memesan paket polos menerima stiker bermerek (atau sebaliknya). | Cetak instruksi kemasan berukuran besar & berwarna kontras di bagian atas *Worksheet PDF*, serta wajibkan foto paket sebelum dilakban pada tahap **QC Foto/Video**. |
| **Logistik** | **Kerusakan Barang Berat / Pecah Belah** (batu pecah atau leher knalpot penyok). | Kerugian dana & sengketa ekspedisi. | Wajibkan opsi **Packing Kayu + Asuransi** saat checkout untuk item berisiko tinggi dan jadikan bukti foto QC sebagai dokumentasi klaim asuransi kurir. |
| **Legal / HKI** | **Pelanggaran Hak Cipta Desain** oleh pengunggah. | Risiko hukum & takedown. | Wajibkan pernyataan kepemilikan hak pakai desain saat upload, sediakan alur *Takedown* cepat di Admin Panel, dan tahan pencairan dana jika terdapat laporan sengketa HKI. |

---

## 11. Keputusan Terkunci & Langkah Selanjutnya

### 11.1 Ringkasan Keputusan Terkunci (Versi 1.1)
1. **Tech Stack Terkunci:** **Rust (`Axum` + `Tokio` + `SQLx` + `usvg/resvg/dxf/image`)** di backend/processing + **SvelteKit + Tailwind CSS + Konva.js** di frontend + **PostgreSQL 16+** + **Cloudflare R2** + **Xendit & Biteship**.
2. **Kategori MVP:** **Knalpot Custom** dan **Merch/Grafir/Laser Custom** diluncurkan bersamaan.
3. **Fokus Produk MVP:** Pemesanan custom langsung dengan produksi Mitra di belakang layar (*backstage fulfillment*); **tanpa marketplace publik** di fase MVP (ditunda ke Fase 3).
4. **Opsi Kemasan MVP:** Mendukung kemasan **Polos** (*unbranded*) dan **Branding** (`maker.id` maupun *custom branding* logo klien).

### 11.2 Langkah Selanjutnya
1. Menyusun **Dokumen Arsitektur Teknis, Kontrak API, & Skema Migrasi SQL PostgreSQL** (termasuk struktur `JSONB` untuk form brief knalpot & grafir serta skema *double-entry ledger*).
2. Melakukan *scaffolding* monorepo proyek `maker.id` di `d:\Maker.ID` (Cargo workspace Rust untuk API/worker + SvelteKit workspace untuk web & studio).
