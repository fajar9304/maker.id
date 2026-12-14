-- ============================================================================
-- maker.id — Skema Database PostgreSQL 16+ (Migrasi Awal MVP v1.1)
-- Prinsip:
--   1. Seluruh nominal uang bertipe BIGINT dalam satuan Rupiah penuh (*_idr).
--   2. ledger_entries bersifat append-only (dilindungi trigger database).
--   3. JSONB digunakan hanya untuk spesifikasi custom dinamis (exhaust/engraving).
-- ============================================================================

CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- ----------------------------------------------------------------------------
-- ENUM TYPES
-- ----------------------------------------------------------------------------
CREATE TYPE user_role AS ENUM ('client', 'vendor', 'admin');
CREATE TYPE kyc_status AS ENUM ('pending', 'approved', 'rejected');
CREATE TYPE product_category AS ENUM ('exhaust', 'engraving');
CREATE TYPE design_purpose AS ENUM ('engraving', 'custom_packaging', 'qc_media', 'proofing_mockup');
CREATE TYPE packaging_type AS ENUM ('plain', 'maker_branded', 'custom_branded');
CREATE TYPE payment_status AS ENUM ('pending', 'paid', 'expired', 'failed', 'refunded');
CREATE TYPE ticket_status AS ENUM (
    'awaiting_vendor',
    'proofing',
    'in_production',
    'qc_pending',
    'ready_to_ship',
    'shipped',
    'completed',
    'disputed',
    'cancelled'
);
CREATE TYPE ledger_entry_type AS ENUM ('debit', 'credit');
CREATE TYPE dispute_status AS ENUM ('open', 'under_review', 'resolved_remake', 'resolved_refund', 'resolved_vendor_payout');
CREATE TYPE job_status AS ENUM ('pending', 'processing', 'done', 'failed');

-- ----------------------------------------------------------------------------
-- 1. IDENTITAS, SESI & MITRA
-- ----------------------------------------------------------------------------
CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT NOT NULL UNIQUE,
    full_name       TEXT NOT NULL,
    password_hash   TEXT NOT NULL,
    role            user_role NOT NULL DEFAULT 'client',
    is_verified     BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE refresh_sessions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash      TEXT NOT NULL UNIQUE,
    expires_at      TIMESTAMPTZ NOT NULL,
    revoked_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_refresh_sessions_user ON refresh_sessions(user_id);

CREATE TABLE vendor_profiles (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id                 UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    shop_name               TEXT NOT NULL,
    city                    TEXT NOT NULL,
    postal_code             TEXT NOT NULL,
    capabilities            JSONB NOT NULL DEFAULT '{}'::jsonb,
    kyc_status              kyc_status NOT NULL DEFAULT 'pending',
    kyc_doc_encrypted       BYTEA,
    bank_account_encrypted  BYTEA,
    daily_capacity          INTEGER NOT NULL DEFAULT 5 CHECK (daily_capacity >= 0),
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ----------------------------------------------------------------------------
-- 2. KATALOG TEMPLATE CUSTOM & MAPPING MITRA
-- ----------------------------------------------------------------------------
CREATE TABLE product_templates (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    category                product_category NOT NULL,
    name                    TEXT NOT NULL,
    slug                    TEXT NOT NULL UNIQUE,
    description             TEXT NOT NULL DEFAULT '',
    specs_schema            JSONB NOT NULL DEFAULT '{}'::jsonb,
    print_area_mm           JSONB,
    tier_discounts          JSONB NOT NULL DEFAULT '[]'::jsonb,
    retail_price_idr        BIGINT NOT NULL CHECK (retail_price_idr >= 0),
    custom_branding_fee_idr BIGINT NOT NULL DEFAULT 0 CHECK (custom_branding_fee_idr >= 0),
    wood_crating_fee_idr    BIGINT NOT NULL DEFAULT 0 CHECK (wood_crating_fee_idr >= 0),
    weight_gram             INTEGER NOT NULL CHECK (weight_gram > 0),
    requires_wood_crating   BOOLEAN NOT NULL DEFAULT FALSE,
    requires_proofing       BOOLEAN NOT NULL DEFAULT FALSE,
    thumbnail_url           TEXT,
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_templates_category_active ON product_templates(category, is_active);
CREATE INDEX idx_templates_name_trgm ON product_templates USING GIN (name gin_trgm_ops);

CREATE TABLE template_vendor_mappings (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    template_id     UUID NOT NULL REFERENCES product_templates(id) ON DELETE CASCADE,
    vendor_id       UUID NOT NULL REFERENCES vendor_profiles(id) ON DELETE CASCADE,
    vendor_cost_idr BIGINT NOT NULL CHECK (vendor_cost_idr >= 0),
    sla_days        INTEGER NOT NULL CHECK (sla_days > 0),
    is_available    BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (template_id, vendor_id)
);

-- ----------------------------------------------------------------------------
-- 3. ASET DESAIN TER-SANITASI
-- ----------------------------------------------------------------------------
CREATE TABLE design_assets (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_user_id       UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    purpose             design_purpose NOT NULL DEFAULT 'engraving',
    private_r2_key      TEXT NOT NULL,
    preview_webp_url    TEXT,
    file_format         TEXT NOT NULL,
    file_size_bytes     BIGINT NOT NULL CHECK (file_size_bytes > 0),
    dpi                 INTEGER,
    dimensions_mm       JSONB,
    sha256_hash         TEXT NOT NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_design_assets_owner ON design_assets(owner_user_id);

-- ----------------------------------------------------------------------------
-- 4. TRANSAKSI, ITEM CUSTOM & TIKET PRODUKSI BACKSTAGE
-- ----------------------------------------------------------------------------
CREATE TABLE orders (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    client_id           UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    subtotal_idr        BIGINT NOT NULL CHECK (subtotal_idr >= 0),
    packaging_fee_idr   BIGINT NOT NULL DEFAULT 0 CHECK (packaging_fee_idr >= 0),
    wood_crating_idr    BIGINT NOT NULL DEFAULT 0 CHECK (wood_crating_idr >= 0),
    shipping_idr        BIGINT NOT NULL DEFAULT 0 CHECK (shipping_idr >= 0),
    total_idr           BIGINT NOT NULL CHECK (total_idr >= 0),
    shipping_address    JSONB NOT NULL,
    payment_status      payment_status NOT NULL DEFAULT 'pending',
    xendit_invoice_id   TEXT UNIQUE,
    xendit_invoice_url  TEXT,
    idempotency_key     TEXT NOT NULL UNIQUE,
    paid_at             TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_orders_client_created ON orders(client_id, created_at DESC);

CREATE TABLE order_items (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id            UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    template_id         UUID NOT NULL REFERENCES product_templates(id) ON DELETE RESTRICT,
    qty                 INTEGER NOT NULL CHECK (qty > 0),
    unit_price_idr      BIGINT NOT NULL CHECK (unit_price_idr >= 0),
    design_asset_id     UUID REFERENCES design_assets(id) ON DELETE RESTRICT,
    packaging_type      packaging_type NOT NULL DEFAULT 'plain',
    packaging_asset_id  UUID REFERENCES design_assets(id) ON DELETE RESTRICT,
    custom_brief        JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_custom_branding_asset CHECK (
        packaging_type <> 'custom_branded' OR packaging_asset_id IS NOT NULL
    )
);
CREATE INDEX idx_order_items_order ON order_items(order_id);

CREATE TABLE production_tickets (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_item_id       UUID NOT NULL UNIQUE REFERENCES order_items(id) ON DELETE RESTRICT,
    vendor_id           UUID REFERENCES vendor_profiles(id) ON DELETE RESTRICT,
    vendor_cost_idr     BIGINT NOT NULL CHECK (vendor_cost_idr >= 0),
    status              ticket_status NOT NULL DEFAULT 'awaiting_vendor',
    max_revisions       INTEGER NOT NULL DEFAULT 2 CHECK (max_revisions >= 0),
    qc_media_urls       JSONB NOT NULL DEFAULT '[]'::jsonb,
    shipping_courier    TEXT,
    shipping_service    TEXT,
    tracking_number     TEXT,
    sla_deadline        TIMESTAMPTZ,
    shipped_at          TIMESTAMPTZ,
    completed_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_tickets_vendor_active
    ON production_tickets(vendor_id, status)
    WHERE status NOT IN ('completed', 'cancelled');

CREATE TABLE proofing_revisions (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id           UUID NOT NULL REFERENCES production_tickets(id) ON DELETE CASCADE,
    revision_no         INTEGER NOT NULL CHECK (revision_no > 0),
    mockup_url          TEXT NOT NULL,
    notes               TEXT NOT NULL DEFAULT '',
    client_feedback     TEXT,
    client_approved_at  TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (ticket_id, revision_no)
);

CREATE TABLE ticket_messages (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id           UUID NOT NULL REFERENCES production_tickets(id) ON DELETE CASCADE,
    sender_user_id      UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    body                TEXT NOT NULL,
    attachment_url      TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_ticket_messages_ticket_time ON ticket_messages(ticket_id, created_at ASC);

-- ----------------------------------------------------------------------------
-- 5. DOUBLE-ENTRY APPEND-ONLY ESCROW LEDGER
-- ----------------------------------------------------------------------------
CREATE TABLE ledger_accounts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code            TEXT NOT NULL UNIQUE,
    account_type    TEXT NOT NULL CHECK (account_type IN ('asset', 'liability', 'revenue', 'expense')),
    owner_vendor_id UUID REFERENCES vendor_profiles(id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ledger_entries (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tx_group_id     UUID NOT NULL,
    account_id      UUID NOT NULL REFERENCES ledger_accounts(id) ON DELETE RESTRICT,
    entry_type      ledger_entry_type NOT NULL,
    amount_idr      BIGINT NOT NULL CHECK (amount_idr > 0),
    reference_type  TEXT NOT NULL,
    reference_id    UUID NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    description     TEXT NOT NULL DEFAULT '',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_ledger_entries_account ON ledger_entries(account_id, created_at DESC);
CREATE INDEX idx_ledger_entries_group ON ledger_entries(tx_group_id);

CREATE OR REPLACE FUNCTION prevent_ledger_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'ledger_entries bersifat append-only dan tidak boleh diubah atau dihapus';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_ledger_entries_immutable
    BEFORE UPDATE OR DELETE ON ledger_entries
    FOR EACH ROW
    EXECUTE FUNCTION prevent_ledger_mutation();

-- ----------------------------------------------------------------------------
-- 6. DISPUTE, JOB QUEUE MVP & AUDIT LOG
-- ----------------------------------------------------------------------------
CREATE TABLE disputes (
    id                          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id                   UUID NOT NULL UNIQUE REFERENCES production_tickets(id) ON DELETE RESTRICT,
    opened_by_user_id           UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    reason                      TEXT NOT NULL,
    client_unboxing_video_url   TEXT NOT NULL,
    status                      dispute_status NOT NULL DEFAULT 'open',
    admin_notes                 TEXT,
    resolved_by_admin_id        UUID REFERENCES users(id) ON DELETE RESTRICT,
    resolved_at                 TIMESTAMPTZ,
    created_at                  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE background_jobs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_type        TEXT NOT NULL,
    payload         JSONB NOT NULL DEFAULT '{}'::jsonb,
    status          job_status NOT NULL DEFAULT 'pending',
    attempts        INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    max_attempts    INTEGER NOT NULL DEFAULT 5 CHECK (max_attempts > 0),
    run_after       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_error      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_background_jobs_pending
    ON background_jobs(run_after)
    WHERE status = 'pending';

CREATE TABLE audit_logs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_user_id   UUID REFERENCES users(id) ON DELETE SET NULL,
    action          TEXT NOT NULL,
    target_type     TEXT NOT NULL,
    target_id       UUID,
    metadata        JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_audit_logs_target ON audit_logs(target_type, target_id, created_at DESC);
