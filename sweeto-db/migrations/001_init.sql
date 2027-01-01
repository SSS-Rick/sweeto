-- Initial schema for Sweeto cake marketplace
-- Compatible with Postgres 14+ (using BIGSERIAL instead of UUIDs)

-- NOTE: Removed uuid-ossp extension since we use BIGSERIAL for IDs

-- 1. BAKERY PROFILE (owner of cakes)
CREATE TABLE bakeries (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    address TEXT NOT NULL,
    commune TEXT NOT NULL,
    is_verified BOOLEAN NOT NULL DEFAULT FALSE,
    delivery_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    delivery_fee_centimes BIGINT NOT NULL DEFAULT 50000, -- 500.00 DZD in centimes
    free_delivery_above_centimes BIGINT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. CAKE ITEMS OFFERED BY BAKERIES
CREATE TABLE cakes (
    id BIGSERIAL PRIMARY KEY,
    bakery_id BIGINT NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    description TEXT,
    production_mode TEXT NOT NULL DEFAULT 'ready_now', -- 'ready_now' or 'made_to_order'
    lead_time_minutes BIGINT NOT NULL DEFAULT 0,
    base_price_centimes BIGINT NOT NULL,
    image_url TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. SIZE VARIANTS & SPECIFICATIONS
CREATE TABLE cake_sizes (
    id BIGSERIAL PRIMARY KEY,
    cake_id BIGINT NOT NULL REFERENCES cakes(id) ON DELETE CASCADE,
    label TEXT NOT NULL,           -- e.g., '6-8 Servings (20cm)'
    price_delta_centimes BIGINT NOT NULL DEFAULT 0,
    sort_order BIGINT NOT NULL DEFAULT 0
);

-- 4. SWEET ADD-ONS & COMPLIMENTS
CREATE TABLE bakery_extras (
    id BIGSERIAL PRIMARY KEY,
    bakery_id BIGINT NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name TEXT NOT NULL,            -- e.g., 'Macaron Box (6 pcs)', 'Golden Sparkler'
    price_centimes BIGINT NOT NULL,
    is_in_stock BOOLEAN NOT NULL DEFAULT TRUE
);

-- 5. CUSTOMER IDENTITY RECORD
CREATE TABLE customers (
    id BIGSERIAL PRIMARY KEY,
    phone TEXT NOT NULL UNIQUE,
    full_name TEXT,
    commune TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. ORDER TRANSACTION LEDGER
CREATE TABLE orders (
    id BIGSERIAL PRIMARY KEY,
    order_number BIGSERIAL UNIQUE,
    customer_id BIGINT NOT NULL REFERENCES customers(id),
    bakery_id BIGINT NOT NULL REFERENCES bakeries(id),
    cake_id BIGINT NOT NULL REFERENCES cakes(id),
    size_id BIGINT REFERENCES cake_sizes(id),

    fulfillment TEXT NOT NULL CHECK (fulfillment IN ('delivery', 'pickup')),
    delivery_address TEXT,

    cake_price_centimes BIGINT NOT NULL,
    extras_price_centimes BIGINT NOT NULL DEFAULT 0,
    total_price_centimes BIGINT NOT NULL,
    platform_fee_centimes BIGINT NOT NULL, -- Sweeto 10% take,

    cake_custom_text VARCHAR(100),         -- Inscription piped onto cake
    order_notes TEXT,

    status TEXT NOT NULL DEFAULT 'placed',

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    responded_at TIMESTAMPTZ,
    ready_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ
);

-- 7. SELECTED EXTRAS PER ORDER
CREATE TABLE order_selected_extras (
    order_id BIGINT NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    extra_id BIGINT NOT NULL REFERENCES bakery_extras(id),
    price_at_order_centimes BIGINT NOT NULL,
    PRIMARY KEY (order_id, extra_id)
);

-- 8. DRIVER DISPATCH TOKENS (EPHEMERAL DISPATCH LINK)
CREATE TABLE driver_dispatch_tokens (
    token_hash VARCHAR(64) PRIMARY KEY, -- SHA-256 hash of random 32-byte secret
    order_id BIGINT NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL,
    claimed_at TIMESTAMPTZ
);

-- 9. BAKERY AUDIT & SLA LEDGER
CREATE TABLE bakery_sla_logs (
    id BIGSERIAL PRIMARY KEY,
    bakery_id BIGINT NOT NULL REFERENCES bakeries(id),
    order_id BIGINT NOT NULL REFERENCES orders(id),
    elapsed_seconds INTEGER NOT NULL,
    points_awarded INTEGER NOT NULL,
    logged_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);