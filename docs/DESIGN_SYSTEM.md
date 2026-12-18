# Standar Sistem Desain — maker.id (`Industrial-Craft Precision`)

Dokumen ini mengunci standar visual, token Tailwind CSS v4, tipografi, komponen, dan aturan UX untuk seluruh antarmuka **maker.id** (Beranda, Knalpot Custom, Studio Grafir 2D, Checkout, dan Portal Mitra). Disusun selaras dengan skill [gemini-frontend-design](file:///d:/Maker.ID/.agents/skills/gemini-frontend-design/SKILL.md) dan [svelte-studio-lean](file:///d:/Maker.ID/.agents/skills/svelte-studio-lean/SKILL.md).

---

## 1. Arah Visual & Prinsip Inti

1. **Karakter Material Nyata (`Industrial-Craft`):** Estetika diambil dari material asli `maker.id` — **batu andesit & marmer** yang presisi dipadu **baja tahan karat / titanium las** — bukan palet krem generik atau gradien ungu *template* AI.
2. **Kejelasan Bengkel & Studio (*Light-First Clarity*):** Permukaan terang ber-kontras tinggi agar form spesifikasi motor, koordinat milimeter, dan status produksi mudah dibaca di layar HP lapangan maupun desktop.
3. **Tanpa Ornamen Palsu:** Tidak ada *eyebrow kicker* di atas judul, tidak ada *badge/chip* dekoratif di dalam kartu, tidak ada penomoran hiasan (`01`, `02`), dan tidak ada penumpukan kartu di dalam kartu (*nested card cages*).

---

## 2. Token Warna Terkunci (Tailwind CSS v4 `@theme`)

Gunakan variabel tema berikut di `frontend/src/app.css` agar seluruh halaman konsisten:

```css
@theme {
  --font-sans: "Plus Jakarta Sans", Inter, ui-sans-serif, system-ui, sans-serif;
  --font-display: "Chakra Petch", "Plus Jakarta Sans", ui-sans-serif, system-ui, sans-serif;

  --color-canvas: #f2f4ef;        /* Latar halaman alabaster dingin */
  --color-surface: #ffffff;       /* Permukaan kerja & panel utama */
  --color-surface-alt: #e5e9e0;   /* Permukaan sekunder */
  --color-border: #cfd5c9;        /* Garis pemisah 1px */

  --color-obsidian: #0d100e;      /* Panel kontras tinggi hitam karbon */
  --color-obsidian-alt: #171c19;  /* Permukaan dalam panel hitam */
  --color-obsidian-border: #27302a;
  --color-obsidian-ink: #f4f6f2;
  --color-obsidian-muted: #9aa49d;

  --color-ink: #0d100e;           /* Teks utama hitam obsidian (kontras > 17:1) */
  --color-ink-muted: #4a524c;     /* Teks pendukung grafit (kontras >= 7.5:1 WCAG AAA) */

  --color-accent: #9ef01a;        /* Electric Lime (CTA utama & meter aktif) */
  --color-accent-hover: #8ce000;  /* Electric Lime hover */
  --color-accent-ink: #0b0e0c;    /* Teks hitam pekat di atas tombol lime (kontras > 13:1) */
  --color-accent-strong: #3d630c; /* Aksen teks hijau tua kontras AA di atas latar terang */
  --color-accent-border: #65a30d; /* Garis sorotan aktif di atas latar terang */
  --color-accent-soft: #ecf8d2;   /* Latar sorotan halus untuk pilihan aktif */

  --color-ok: #15803d;            /* Status QC lulus / Proofing disetujui */
  --color-warn: #b45309;          /* Peringatan disclaimer / menunggu approval */
  --color-danger: #b91c1c;        /* Error validasi / sengketa */
}
```

### Aturan Pemakaian Warna
- Maksimal **1 warna aksen primer** (`--color-accent`) per layar untuk menandai tindakan utama (*Primary CTA*).
- Warna semantik (`ok`, `warn`, `danger`) hanya dipakai untuk status nyata di tabel/Kanban produksi, hasil validasi form, atau peringatan kepatuhan knalpot/packing kayu.

---

## 3. Tipografi (Maksimal 2 Font Family & 3 Skala Body)

Mengikuti aturan ketat `gemini-frontend-design`:

1. **Pasangan Font (Maksimal 2 Family):**
   - **Display & Judul Teknis (`--font-display`):** `Chakra Petch` (600/700) — karakter geometris bersudut presisi khas otomotif dan perangkat keras manufaktur.
   - **UI Body (`--font-sans`):** `Plus Jakarta Sans` (atau `Inter` sebagai fallback sistem yang bersih) — tegas, modern, dan optimal untuk keterbacaan Bahasa Indonesia.
   - **Dilarang Menambah Font Monospace ke-3 untuk Harga/Ukuran:** Gunakan `font-variant-numeric: tabular-nums` pada font utama agar nominal Rupiah (`Rp 850.000`) dan ukuran milimeter (`150 x 200 mm`) tetap sejajar rapi tanpa membebani unduhan font di jaringan 4G.
2. **Skala Ukuran Body Terkunci (Maksimal 3 Ukuran di Bawah Hero):**
   - `heading` (`1.125rem` / `18px`, `font-semibold`): judul kartu, subbagian form, judul modal.
   - `body` (`1rem` / `16px`, `font-normal`): seluruh paragraf, input form, dan daftar poin (panjang baris `<= 65ch`).
   - `sm` (`0.875rem` / `14px`, `font-medium` atau `normal`): label input, teks bantuan, metadata tabel.
   - *Pengecualian:* `<h1>` utama dan *wordmark* `maker.id` di navbar boleh berskala besar (`clamp(2rem, 4.5vw, 3.5rem)` dengan `tracking: -0.03em`).
   - **Aturan Keterbacaan:** Dilarang menaruh teks `< 13px` (`0.8125rem`) *above the fold*, dan gunakan **Sentence case** untuk seluruh label UI (hindari `ALL CAPS` ber-tracking lebar).

---

## 4. Layout, Navigasi & Pola Komponen MVP

1. **Header & Navigasi:**
   - Satu baris ringkas di desktop dengan *wordmark* `maker.id` yang paling dominan secara visual, dipisahkan bersih (`1px solid var(--color-border)`) dari konten saat di-scroll.
   - Hanya menautkan alur inti MVP (`Knalpot Custom`, `Studio Grafir 2D`, dan nanti `Portal Mitra`) — tanpa tautan marketplace publik.
2. **Halaman Pembuka vs Halaman Kerja:**
   - **Beranda (`/`):** Menggunakan komposisi pembuka non-split yang langsung menjelaskan manfaat layanan (<= 25 kata pendukung, 1 aksi utama, tanpa *KPI footer strip*) lalu berlanjut ke pemilihan jalur produksi **Knalpot Custom** dan **Studio Grafir 2D** dengan pemisahan garis/whitespace bersih.
   - **Halaman Kerja (`/exhaust`, `/studio`, `/vendor`):** Langsung dibuka pada workspace/form konfigurasi tanpa banner pemasaran `100vh`.
3. **Kontrol Form & Pilihan Mode:**
   - Gunakan `<select>`, radio group, atau *segmented control* terhubung untuk memilih `packaging_type` (**Polos**, **Branding maker.id**, **Custom Branding**), material, dan opsi penggunaan knalpot — bukan deretan tombol berbingkai terpisah.
   - Setiap `<label>` wajib memiliki `for` yang cocok dengan `id` input.
   - Setiap layar checkout/konfigurasi memiliki maksimal **1 Primary CTA** di ringkasan harga.
4. **Kanvas Studio 2D (`Konva.js`):**
   - Tampilkan dimensi kerja nyata (`mm`), zona aman grafir (*dashed guideline*), dan kontrol koordinat numerik berdampingan dengan kanvas agar tetap presisi di layar sentuh mobile.
   - Wajib memutar preview raster aman (`WebP`/`PNG`) hasil backend Rust; dilarang keras merender `<svg>` mentah di DOM.

---

## 5. Motion, Performa & Checklist Pra-Pengiriman

1. **Transisi Brisk & Spesifik:**
   - Durasi `140ms–220ms` dengan kurva `cubic-bezier(0.22, 1, 0.36, 1)` hanya pada properti spesifik (`color`, `background-color`, `border-color`, `transform`, `opacity`). **Dilarang `transition: all` / `transition-all`.**
   - Wajib menghormati `@media (prefers-reduced-motion: reduce)`.
2. **Checklist Wajib Sebelum Menyatakan Task UI Selesai:**
   - [ ] `npm run check` (`0 errors, 0 warnings`) dan `npm run build` lulus.
   - [ ] Tidak ada *eyebrow kicker*, *badge* dekoratif, penomoran `01/02`, maupun *nested card-in-card*.
   - [ ] Tidak ada *em-dash* / *spaced en-dash* pada *copywriting* antarmuka yang dibuat.
   - [ ] Responsif tanpa *horizontal overflow* di viewport desktop (`1280x800`) dan mobile (`390x844`).
