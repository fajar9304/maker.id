# Kontrak REST API v1 — maker.id (MVP)

Dokumen ini mendefinisikan kontrak HTTP/JSON antara **Frontend SvelteKit** dan **Backend Rust (`Axum`)**.

---

## 1. Konvensi Global

- **Base Path:** `/api/v1`
- **Format Body:** `application/json` (kecuali endpoint upload yang memakai `multipart/form-data`), penamaan field **`snake_case`**.
- **Mata Uang:** Semua nominal rupiah memakai integer `i64` dengan akhiran `_idr` (contoh: `450000`).
- **Autentikasi:** `Authorization: Bearer <access_token>` (JWT TTL 15 menit) + cookie `HttpOnly` untuk refresh token.
- **Idempotency:** Endpoint mutasi finansial (`POST /orders`, `POST /admin/vendors/*/payout`, webhooks) wajib menyertakan header `Idempotency-Key: <uuid-v4>`.
- **Pagination:** Query `?cursor=<uuid>&limit=20` (maks `limit=50`).

### Format Standar Error (`4xx` / `5xx`)
```json
{
  "error": {
    "code": "INVALID_PROOFING_STATE",
    "message": "Tiket produksi harus disetujui klien sebelum masuk produksi.",
    "details": { "ticket_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" },
    "request_id": "req_01JFM..."
  }
}
```

---

## 2. Auth & Profil

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/auth/register` | Public | Daftar akun klien baru (`email`, `phone`, `full_name`, `password`). Mengembalikan `201 Created` + access token + set cookie refresh. |
| `POST` | `/auth/login` | Public | Login (`email`, `password`). Verifikasi Argon2id. Mengembalikan `200 OK` + user summary + access token. |
| `POST` | `/auth/refresh` | Cookie | Rotasi refresh token; mengembalikan access token baru (`200 OK`) atau `401`. |
| `POST` | `/auth/logout` | Auth | Cabut sesi di `refresh_sessions` dan hapus cookie (`204 No Content`). |
| `GET` | `/me` | Auth | Ambil profil user saat ini + status `vendor_profile` bila terdaftar (`200 OK`). |

---

## 3. Katalog Template & Kalkulasi Harga

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `GET` | `/templates` | Public | Filter `?category=exhaust\|engraving&q=...&material=...&cursor=...&limit=20`. Mengembalikan daftar `product_templates` aktif. |
| `GET` | `/templates/:slug` | Public | Detail template lengkap dengan `specs_schema`, `print_area_mm`, aturan *packing kayu*, dan tier diskon kuantitas. |
| `POST` | `/pricing/estimate` | Public | Hitung rincian harga sebelum checkout.<br>Req: `{ "template_id", "qty", "packaging_type", "requires_wood_crating" }`<br>Res: `{ "unit_price_idr", "subtotal_idr", "packaging_fee_idr", "wood_crating_idr", "estimated_sla_days" }`. |

---

## 4. Design Assets & Packaging Branding

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/designs/upload` | Auth | `multipart/form-data`: `file` (`SVG/DXF/PDF/PNG/JPG` <= 25 MB) + optional `template_id`.<br>Menjalankan pipeline sanitasi Rust (`usvg/resvg/image/dxf`).<br>Res (`201`): `{ "id", "preview_webp_url", "file_format", "dpi", "dimensions_mm", "fits_template": true }`. |
| `GET` | `/designs/:id` | Owner/Admin | Detail metadata aset desain (hanya pemilik `owner_user_id` atau `admin`). |
| `POST` | `/packaging-assets/upload` | Auth | `multipart/form-data`: unggah logo untuk opsi `custom_branded` (`SVG/PNG/PDF` <= 10 MB). Mengembalikan `design_asset_id` dengan `purpose = "custom_packaging"`. |

---

## 5. Logistik, Checkout & Pesanan Klien

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/shipping/rates` | Auth | Hitung ongkir reguler & kargo via Biteship.<br>Req: `{ "destination_postal_code", "destination_area_id", "items": [{ "template_id", "qty" }] }`<br>Res: daftar opsi kurir (`courier_code`, `service_type` [`regular`/`cargo`], `price_idr`, `etd_days`, `insurance_idr`). |
| `POST` | `/orders` | `client` | Buat pesanan + invoice Xendit (wajib header `Idempotency-Key`).<br>Req: `{ "items": [{ "template_id", "qty", "design_asset_id", "packaging_type", "packaging_asset_id", "custom_brief" }], "shipping_address": {...}, "selected_courier": {...}, "wood_crating": true }`<br>Res (`201`): `{ "order_id", "total_idr", "payment_status": "pending", "xendit_invoice_url", "expires_at" }`. |
| `GET` | `/orders` | `client` | Daftar pesanan milik klien (`WHERE client_id = $auth_user_id`). |
| `GET` | `/orders/:id` | `client` | Detail order, item, status `production_tickets`, foto/video QC, dan nomor resi. |
| `POST` | `/orders/:id/confirm-delivery` | `client` | Klien konfirmasi barang diterima baik -> memicu pelepasan *escrow* ke `vendor_payable` (`200 OK`). |
| `POST` | `/orders/:id/dispute` | `client` | Ajukan komplain/sengketa (`ticket_id`, `reason`, `unboxing_video_asset_id`). Membekukan *escrow* hingga keputusan Admin (`201 Created`). |

---

## 6. Digital Proofing & Chat Tiket

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/tickets/:id/proofings` | `vendor` | Mitra unggah mockup proofing (`mockup_image`, `notes`). Gagal jika revisi > batas maksimal tanpa persetujuan admin (`201 Created`). |
| `POST` | `/tickets/:id/proofings/:rev_id/approve` | `client` | Klien menyetujui proofing -> mengubah status tiket menjadi `in_production` (`200 OK`). |
| `POST` | `/tickets/:id/proofings/:rev_id/request-revision` | `client` | Klien meminta revisi dengan catatan (terhitung dalam kuota maks 2x revisi gratis). |
| `GET` | `/tickets/:id/messages` | Participant | Ambil chat yang menempel pada tiket (khusus `client` pemilik order, `vendor` pelaksana, atau `admin`). |
| `POST` | `/tickets/:id/messages` | Participant | Kirim pesan teks/lampiran pada tiket. Kontak langsung/nomor WA disaring (*redacted*) sebelum transaksi selesai. |

---

## 7. Portal Mitra / Vendor (Backstage)

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/vendor/kyc` | Auth | Pengajuan/pembaruan profil bengkel/workshop (`shop_name`, `city`, `capabilities`, foto workshop/mesin, NIK/NPWP terenkripsi, rekening bank). |
| `GET` | `/vendor/mappings` | `vendor` | Daftar template yang di-assign ke Mitra beserta `vendor_cost_idr` dan `sla_days`. |
| `PATCH` | `/vendor/mappings/:id` | `vendor` | Update ketersediaan (`is_available`) dan kapasitas harian workshop. |
| `GET` | `/vendor/tickets` | `vendor` | Daftar antrean tiket produksi Mitra (filter `?status=...`). Harga jual ke klien disembunyikan; hanya tampil `vendor_cost_idr` & spesifikasi kerja. |
| `GET` | `/vendor/tickets/:id/download-bundle` | `vendor` | Mengembalikan URL unduhan sementara (TTL 15 menit, domain `files.maker.id`) berisi file vector desain, logo kemasan custom (jika ada), dan *Worksheet PDF* (termasuk instruksi **POLOS / BRANDING**). |
| `POST` | `/vendor/tickets/:id/qc` | `vendor` | Wajib unggah minimal 1 foto/video QC produk & foto kemasan sebelum masuk `ready_to_ship` (`200 OK`). |
| `POST` | `/vendor/tickets/:id/ship` | `vendor` | Input `tracking_number` atau picu pickup Biteship. Ditolak (`409 Conflict`) bila QC belum diunggah (`200 OK`). |
| `GET` | `/vendor/ledger` | `vendor` | Ringkasan saldo tertahan vs siap cair dan riwayat mutasi `ledger_entries` milik Mitra. |

---

## 8. Admin Operations Panel

| Method | Path | Role | Deskripsi & Payload Ringkas |
| :--- | :--- | :--- | :--- |
| `POST` | `/admin/vendors/:id/kyc` | `admin` | Setujui atau tolak KYC Mitra (`action`: `approve`/`reject`, `notes`). |
| `POST` | `/admin/templates` | `admin` | Tambah/perbarui `product_templates` dan `template_vendor_mappings`. |
| `POST` | `/admin/tickets/:id/assign` | `admin` | Tugaskan atau pindahkan `Production Ticket` ke `vendor_id` tertentu. |
| `POST` | `/admin/disputes/:id/resolve` | `admin` | Keputusan mediasi (`resolution`: `release_to_vendor` \| `remake` \| `refund_to_client`, `notes`). Menulis entri ledger secara atomik. |
| `POST` | `/admin/ledger/reconcile` | `admin` | Jalankan/lihat hasil rekonsiliasi saldo ledger terhadap laporan Xendit. |

---

## 9. Webhooks Eksternal

| Method | Path | Verifikasi | Perilaku Wajib |
| :--- | :--- | :--- | :--- |
| `POST` | `/webhooks/xendit` | Header `x-callback-token` + verifikasi balik ke Xendit API | Idempoten via `xendit_invoice_id`/`external_id`. Saat `PAID`: catat jurnal `asset:xendit_clearing` -> `liability:escrow_hold`, lalu buat `production_tickets` & jadwalkan notifikasi. |
| `POST` | `/webhooks/biteship` | Signature header Biteship | Update status pengiriman tiket; saat status `delivered`, jadwalkan *auto-complete* H+3 hari di `background_jobs` jika klien belum konfirmasi manual dan tidak ada dispute aktif. |
