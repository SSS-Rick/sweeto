-- Initial schema for Sweeto cake marketplace
-- Compatible with Postgres 14+

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Bakery profile (owner of cakes)
CREATE TABLE bakeries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    address TEXT NOT NULL,
    commune TEXT NOT NULL,
    is_verified BOOLEAN NOT NULL DEFAULT FALSE,
    delivery_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    delivery_fee_dzd INTEGER NOT NULL DEFAULT 500,
    free_delivery_above_dzd INTEGER,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Cake items offered by bakeries
CREATE TABLE cakes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    image_url TEXT,
    is_ready_now BOOLEAN NOT NULL DEFAULT TRUE,       -- ReadyNow vs MadeToOrder
    lead_time_minutes INTEGER,                           -- Only for MadeToOrder
    base_price_dzd INTEGER NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Size options for a cake
CREATE TABLE cake_sizes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    cake_id UUID NOT NULL REFERENCES cakes(id) ON DELETE CASCADE,
    name TEXT NOT NULL,           -- "Small", "Medium", "Large"
    weight_g INTEGER,             -- Optional weight hint
    price_delta_dzd INTEGER NOT NULL DEFAULT 0,  -- Difference from base
    sort_order INTEGER NOT NULL DEFAULT 0
);

-- Optional extras (macarons, candles, etc.)
CREATE TABLE extras (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    price_dzd INTEGER NOT NULL,
    is_available BOOLEAN NOT NULL DEFAULT TRUE
);

-- Customers (phone is primary identifier, we don't require accounts)
CREATE TABLE customers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    phone TEXT NOT NULL UNIQUE,
    name TEXT,
    notification_preference TEXT,  -- 'push', 'sms', 'whatsapp'
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Orders (the two-sided marketplace transaction)
CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    customer_id UUID NOT NULL REFERENCES customers(id) ON DELETE CASCADE,
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    cake_id UUID NOT NULL REFERENCES cakes(id),
    size_id UUID REFERENCES cake_sizes(id),
    
    chosen_at TIMESTAMPTZ NOT NULL DEFAULT now(),      -- When the order was placed
    responded_at TIMESTAMPTZ,                           -- When bakery accepted/rejected
    baking_started_at TIMESTAMPTZ,
    ready_at TIMESTAMPTZ,
    delivery_started_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,

    status TEXT NOT NULL CHECK (status IN ('placed', 'negotiating', 'baking', 'ready', 'out_for_delivery', 'delivered', 'cancelled', 'declined')),
    
    total_dzd INTEGER NOT NULL,
    sweeto_fee_dzd INTEGER NOT NULL,
    
    delivery_method TEXT NOT NULL CHECK (delivery_method IN ('delivery', 'pickup')),
    delivery_fee_dzd INTEGER NOT NULL DEFAULT 0,
    delivery_address TEXT,
    
    contact_notes TEXT,
    custom_message TEXT,
    customer_extra_ids UUID[],  -- Array of selected extras
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Bakery response score (for quality incentive)
CREATE TABLE bakery_response_scores (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    response_seconds INTEGER NOT NULL,
    points INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
