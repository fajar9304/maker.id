---
name: graph-context-ops
description: >-
  Operate and maintain the repository's Graphify knowledge graph on Windows PowerShell to save
  tokens during code exploration, architecture lookups, and post-change synchronization.
  Use before broad codebase searches or after significant file/doc changes.
---

# Graph Context Ops (Graphify) — maker.id

Gunakan knowledge graph di `graphify-out/` untuk menavigasi proyek `maker.id` dengan hemat token.

## 1. Fast Path: Query Sebelum Baca File Banyak
Selalu cek apakah `graphify-out/graph.json` tersedia. Jalankan query dengan batas token (`--budget`) untuk mengambil konteks inti terlebih dahulu:

```powershell
# Broad context (BFS) dengan batas 1500 token
graphify query "alur escrow ledger dan qc" --budget 1500

# Trace jalur spesifik (DFS)
graphify query "svg upload sanitization pipeline" --dfs --budget 1200

# Cari hubungan terpendek antar dua konsep/modul
graphify path "DesignAsset" "ProductionTicket"

# Penjelasan singkat sebuah node
graphify explain "ledger_entries"
```

Atau baca ringkasan tingkat tinggi langsung dari `graphify-out/GRAPH_REPORT.md` (`God Nodes` dan `Surprising Connections`).

## 2. Sinkronisasi Graph Setelah Perubahan
- **Otomatis untuk Kode:** Git `post-commit` hook Graphify sudah terpasang (`.git/hooks/post-commit`) dan otomatis memperbarui AST graph setiap kali terjadi `git commit` pada file kode.
- **Cek Status Hook (PowerShell):**
  ```powershell
  graphify hook status
  ```
- **Manual / Dokumen Berubah:** Jika ada penambahan/perubahan dokumen Markdown (`docs/*.md`, `PRD.md`) atau ingin memperbarui graph sebelum commit, jalankan pipeline `/graphify . --update` sesuai skill global `graphify`.

## 3. Aturan Efisiensi Token
- Gunakan hasil `source_location` dari `graphify query` untuk langsung membaca bagian file yang relevan via `read_file` (`StartLine` & `EndLine`), hindari membaca seluruh file besar berulang kali.
- Jangan meng-commit file sementara `graphify-out/.graphify_*` ke Git (sudah dikecualikan di `.gitignore`).
