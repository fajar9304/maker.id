---
name: svelte-studio-lean
description: >-
  Lightweight frontend and 2D Konva.js studio guidelines for maker.id (SvelteKit + Tailwind CSS).
  Use whenever creating or modifying UI routes, custom brief forms, packaging selectors, or the
  2D design placement canvas under frontend/.
---

# SvelteKit & Studio 2D Lean Runbook — maker.id

Target utama frontend adalah **bundle sangat kecil**, **LCP < 2.0s pada 4G Indonesia**, **estetika modern yang konsisten**, dan **kode UI bersih tanpa over-abstraction**.

> **Sinergi Desain Wajib:** Selalu jalankan bersama skill [gemini-frontend-design](file:///d:/Maker.ID/.agents/skills/gemini-frontend-design/SKILL.md) dan patuhi seluruh token warna, tipografi (maks 2 font + `tabular-nums`, 3 skala body), tata letak, serta checklist visual di [DESIGN_SYSTEM.md](file:///d:/Maker.ID/docs/DESIGN_SYSTEM.md).

## 1. Prinsip Ponytail di Frontend
1. **Native First:** Gunakan semantic HTML (`<form>`, `<dialog>`, `<details>`), SvelteKit `load` & `form actions`, dan utilitas Tailwind CSS. Jangan pasang library UI component berat atau state-management eksternal yang tidak diperlukan.
2. **Strict TypeScript:** Definisikan tipe payload agar cocok 1:1 dengan kontrak `snake_case` di [API_CONTRACT.md](file:///d:/Maker.ID/docs/API_CONTRACT.md). Format mata uang Rupiah lewat `Intl.NumberFormat('id-ID')` dari integer `*_idr`.

## 2. Keamanan & Performa Custom Design Studio 2D
1. **Dilarang Render SVG Upload Mentah:** Kanvas Konva.js dan preview etalase **hanya boleh memuat URL `preview_webp_url`** hasil render aman backend Rust. Jangan pernah menaruh string `<svg>` upload user ke `{@html ...}` atau `<img src="data:image/svg+xml...">`.
2. **Lazy-Load Konva.js:** Import `konva` secara dinamis (`onMount` / dynamic `import('konva')`) khusus di rute Studio 2D agar halaman katalog, checkout, dan brief knalpot tetap super ringan.
3. **Konversi Koordinat Akurat:** Pastikan koordinat kanvas piksel selalu dinormalisasi ke satuan milimeter (`x_mm`, `y_mm`, `width_mm`, `height_mm`, `rotation_deg`) terhadap `print_area_mm` template sebelum dikirim ke `custom_brief`.

## 3. UX Wajib MVP
- **Kategori Knalpot:** Form brief dinamis menampilkan disclaimer knalpot harian vs kompetisi serta validasi lengkap merk/model/tahun/cc motor.
- **Kemasan Polos & Branding:** Tampilkan pilihan jelas (`Polos`, `Branding maker.id`, `Custom Branding Klien`) beserta pratinjau biaya tambahan sebelum checkout.
- **Packing Kayu:** Jika template memiliki `requires_wood_crating = true` (batu alam/marmer/knalpot tertentu), kunci opsi *packing kayu + asuransi* agar transparan bagi pembeli.

## 4. Verification Gate Wajib
```powershell
npm run check
npm run build
```
