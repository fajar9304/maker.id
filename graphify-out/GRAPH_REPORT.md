# Graph Report - .  (2026-12-11)

## Corpus Check
- Corpus is ~18,874 words - fits in a single context window. You may not need a graph.

## Summary
- 250 nodes · 369 edges · 22 communities (18 shown, 4 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 10 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 17
- Community 20

## God Nodes (most connected - your core abstractions)
1. `DomainError` - 18 edges
2. `AppError` - 14 edges
3. `production_tickets Table` - 11 edges
4. `compilerOptions` - 10 edges
5. `estimate_price()` - 9 edges
6. `estimate_pricing()` - 8 edges
7. `DbError` - 8 edges
8. `insert_balanced_ledger_entries()` - 8 edges
9. `api Crate` - 7 edges
10. `users Table` - 7 edges

## Surprising Connections (you probably didn't know these)
- `SvelteKit & Studio 2D Lean Runbook` --semantically_similar_to--> `Native Media & Design Sanitizer Pipeline`  [INFERRED] [semantically similar]
  .agents/skills/svelte-studio-lean/SKILL.md → docs/ARCHITECTURE.md
- `Atomic Ledger & Ticket State Machine Pattern` --references--> `ledger_entries Table`  [EXTRACTED]
  .agents/skills/rust-zero-mistake/SKILL.md → docs/DATABASE_SCHEMA.sql
- `Atomic Ledger & Ticket State Machine Pattern` --references--> `production_tickets Table`  [EXTRACTED]
  .agents/skills/rust-zero-mistake/SKILL.md → docs/DATABASE_SCHEMA.sql
- `Zero-Mistake Non-Negotiable Invariants` --references--> `ledger_entries Table`  [EXTRACTED]
  AGENTS.md → docs/DATABASE_SCHEMA.sql
- `Zero-Mistake Non-Negotiable Invariants` --references--> `packaging_type ENUM`  [EXTRACTED]
  AGENTS.md → docs/DATABASE_SCHEMA.sql

## Import Cycles
- 2-file cycle: `backend/crates/api/src/error.rs -> backend/crates/domain/src/lib.rs -> backend/crates/api/src/error.rs`

## Hyperedges (group relationships)
- **End-to-End Escrow & Append-Only Double-Entry Ledger Flow** — docs_api_contract_orders_checkout_endpoints, docs_api_contract_external_webhooks, docs_architecture_double_entry_ledger, docs_database_schema_ledger_entries, docs_database_schema_prevent_ledger_mutation [EXTRACTED 1.00]
- **SVG/CAD Design Upload, Sanitization & Secure Preview Pipeline** — prd_custom_design_studio_2d, _agents_skills_svelte_studio_lean_skill_svelte_studio_lean, docs_api_contract_designs_upload_endpoint, docs_architecture_media_sanitizer_pipeline, docs_database_schema_design_assets [EXTRACTED 1.00]
- **Polos/Branding Packaging Instruction & Mandatory QC Verification Flow** — prd_packaging_options, docs_database_schema_order_items, docs_database_schema_production_tickets, docs_api_contract_vendor_portal_endpoints, prd_qc_and_return_policy [EXTRACTED 1.00]

## Communities (22 total, 4 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.08
Nodes (42): Atomic Ledger & Ticket State Machine Pattern, Zero-Mistake Non-Negotiable Invariants, Admin Operations Endpoints (/admin/*), Auth & Profile Endpoints (/auth/*, /me), Design & Packaging Asset Endpoints (/designs/*, /packaging-assets/upload), External Webhooks (/webhooks/xendit, /webhooks/biteship), Shipping, Orders & Dispute Endpoints (/shipping/rates, /orders/*), Digital Proofing & Ticket Chat Endpoints (/tickets/:id/proofings*, /messages) (+34 more)

### Community 1 - "Community 1"
Cohesion: 0.12
Nodes (26): main(), Error, Result, AppState, build_router(), estimate_pricing(), health_and_templates_endpoints_work(), health_handler() (+18 more)

### Community 2 - "Community 2"
Cohesion: 0.16
Nodes (19): create_pool(), DbError, insert_balanced_ledger_entries(), Error, Result, String, Uuid, run_migrations() (+11 more)

### Community 3 - "Community 3"
Cohesion: 0.16
Nodes (16): EngravingBrief, ExhaustBrief, PlacementMm, Option, Result, String, DomainError, String (+8 more)

### Community 4 - "Community 4"
Cohesion: 0.18
Nodes (13): AppError, ErrorBody, ErrorEnvelope, Option, Self, String, From, Into (+5 more)

### Community 5 - "Community 5"
Cohesion: 0.11
Nodes (19): devDependencies, svelte, svelte-check, @sveltejs/adapter-node, @sveltejs/kit, @sveltejs/vite-plugin-svelte, tailwindcss, @tailwindcss/vite (+11 more)

### Community 6 - "Community 6"
Cohesion: 0.18
Nodes (15): Gemini Frontend Design Skill, Graph Context Ops (Graphify Workflow), Ponytail Technical Debt Marker (// ponytail:), Ponytail Decision Ladder (1-6), Ponytail Anti-Bloat Discipline, Rust Zero-Mistake Engineering Runbook, SvelteKit & Studio 2D Lean Runbook, Graph-First Token Efficiency Rule (+7 more)

### Community 7 - "Community 7"
Cohesion: 0.31
Nodes (13): detect_format(), DetectedFormat, DxfBounds, inspect_dxf_bounds(), inspect_raster_image(), MediaError, Result, String (+5 more)

### Community 8 - "Community 8"
Cohesion: 0.15
Nodes (12): dependencies, konva, konva, name, private, scripts, build, check (+4 more)

### Community 9 - "Community 9"
Cohesion: 0.15
Nodes (8): EngravingBrief, ExhaustBrief, PackagingType, PlacementMm, PriceEstimateRequest, PriceEstimateResponse, ProductCategory, ProductTemplate

### Community 10 - "Community 10"
Cohesion: 0.15
Nodes (12): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+4 more)

### Community 11 - "Community 11"
Cohesion: 0.39
Nodes (8): estimate_custom_branded_charges_per_unit(), estimate_plain_with_discount_and_required_crating(), estimate_price(), PriceEstimateInput, PriceEstimateOutput, rejects_overflow_and_zero_qty(), PackagingType, Result

### Community 12 - "Community 12"
Cohesion: 0.33
Nodes (4): AppConfig, Option, Self, String

### Community 13 - "Community 13"
Cohesion: 0.33
Nodes (6): Custom Design Studio 2D, Alur B — Merch & Grafir/Laser Custom (Studio-to-Order), Alur A — Knalpot Custom (Brief-to-Order), Digital Proofing & Client Approval, Opsi Kemasan Polos & Branding, Mandatory QC Media & Custom Return Policy

## Knowledge Gaps
- **47 isolated node(s):** `Custom Design Studio 2D`, `Packing Kayu & Asuransi Kargo`, `Mandatory QC Media & Custom Return Policy`, `Rust Cargo Workspace (4 Crates)`, `Templates & Pricing Endpoints (/templates, /pricing/estimate)` (+42 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DomainError` connect `Community 3` to `Community 2`, `Community 11`, `Community 4`?**
  _High betweenness centrality (0.112) - this node is a cross-community bridge._
- **Why does `AppError` connect `Community 4` to `Community 1`, `Community 3`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **What connects `Custom Design Studio 2D`, `Packing Kayu & Asuransi Kargo`, `Mandatory QC Media & Custom Return Policy` to the rest of the system?**
  _47 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.08013937282229965 - nodes in this community are weakly interconnected._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.12169312169312169 - nodes in this community are weakly interconnected._
- **Should `Community 5` be split into smaller, more focused modules?**
  _Cohesion score 0.10526315789473684 - nodes in this community are weakly interconnected._