# Sweeto Architecture & System Specification
**Product:** Sweeto (gato) — On-Demand Artisanal Cake Marketplace  
**Market:** Algeria (Multi-Wilaya, Phone-First, Local Logistics)  
**Document Class:** Enterprise Architectural Blueprint & Engineering Specification  
**Version:** 1.0.0 (Production Blueprint)

---

## 1. Executive Summary & Value Proposition

Sweeto solves the fragmented, low-transparency market for celebratory and custom cakes in Algeria. Traditional transactions require physical visits, uncertain lead times, and cash friction. 

Sweeto provides a synchronized marketplace ecosystem across three distinct actors:
1. **The Customer:** Discovers local bakeries, customizes cake sizing/fillings/messages, and receives accurate delivery or pickup commitments.
2. **The Bakery:** Digital storefront managing ready-now inventory vs. made-to-order queues, custom sweet add-ons, on/off delivery toggles, and direct phone-dispatch SLAs.
3. **The Logistics Actor:** Bakery-managed couriers or independent dispatchers operating through ephemeral dispatch tokens with turn-by-turn routing and secure PIN handoff.

```
+------------------+         REST / WS           +-----------------------+
|   Customer App   | <-------------------------> |                       |
| (Mobile PWA/Web) |                             |      Sweeto VPS       |
+------------------+                             |     (Rust / Axum)     |
                                                 |                       |
+------------------+         REST / WS           |  - Order Orchestrator |
|    Bakery App    | <-------------------------> |  - SLA Scoring Engine |
| (Admin & Ops)    |                             |  - Image Pipeline     |
+------------------+                             |  - Auth & Rate Limiter|
                                                 |                       |
+------------------+     Ephemeral HTTPS Link    |                       |
| Minimal Dispatch | <-------------------------+ +-----------+-----------+
| (Driver Web App) |                                         |
+------------------+                                         | Connection Pool (sqlx)
                                                             v
                                                 +-----------------------+
                                                 |   PostgreSQL Engine   |
                                                 | (ACID / JSONB / GiST) |
                                                 +-----------------------+
```

---

## 2. Core Tri-Party Topology & Workflow

### 2.1 The Marketplace Interaction Flow

```
Customer                Sweeto Core VPS                  Bakery Partner            Delivery Driver
   |                           |                               |                          |
   |-- 1. Browse Catalog ----->|                               |                          |
   |   (Filter by Commune)     |                               |                          |
   |                           |                               |                          |
   |-- 2. Submit Custom Order ->|                               |                          |
   |   (Size, Extras, Hand-off)|-- 3. Push Alert (WebSocket) ->|                          |
   |                           |    Start 10-Min Response SLA  |                          |
   |                           |                               |-- 4. Initiate Call ----->| Customer phone
   |                           |                               |    (Clarify specifics)   | ring / confirm
   |                           |<-- 5. Mark Handshake Done ----|                          |
   |                           |    Evaluate SLA Points        |                          |
   |                           |    (50 / 10 / -25 pts)        |                          |
   |                           |                               |                          |
   |<-- 6. Status: In Prep ----|                               |-- 6. Starts Baking       |
   |                           |<-- 7. Ready for Dispatch -----|                          |
   |                           |                               |                          |
   |                           |--- 8. Generate Driver Link -->|-- Shares via WhatsApp -->|
   |                           |       (One-time HMAC token)   |                          | Opens lightweight web app
   |<-- 9. Out For Delivery ---|<-- 10. Driver Confirms Pickup ---------------------------|
   |                           |                                                          |
   |-- 11. Hands 4-Digit PIN ------------------------------------------------------------>| Enters PIN on web app
   |                           |<-- 12. Complete Order (PIN valid) -----------------------|
   |<-- 13. Order Completed ---|
```

### 2.2 The 10-Minute SLA Engine & Gamification Rule

To prevent unfulfilled orders, every incoming order triggers a strict countdown on the backend:

- **Window T < 60 seconds (Blazing Fast):** +50 Points awarded to the bakery. Direct algorithmic priority in the customer home feed algorithm.
- **Window 1 min <= T <= 10 mins (Standard):** +10 Points awarded.
- **Window T > 10 mins (Breach):** -25 Points penalty. The system flags the order and issues an automated fallback alert to the customer offering alternative bakeries in their commune.

---

## 3. Data Architecture & Relational Schema

Database: PostgreSQL 16+ with extensions `uuid-ossp` and `pgcrypto`. All financial balances are modeled strictly as **64-bit unsigned integers (Centimes: 1 DZD = 100 Centimes)** to avoid floating-point drift.

```sql
-- Core Extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 1. BAKERIES TABLE
CREATE TABLE bakeries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(128) NOT NULL,
    phone VARCHAR(20) NOT NULL UNIQUE,
    address TEXT NOT NULL,
    commune VARCHAR(64) NOT NULL,
    wilaya_code SMALLINT NOT NULL DEFAULT 31, -- Default Oran (31)
    is_verified BOOLEAN NOT NULL DEFAULT FALSE,
    delivery_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    delivery_fee_centimes BIGINT NOT NULL DEFAULT 40000, -- 400.00 DZD
    free_delivery_threshold_centimes BIGINT,
    rating_score INTEGER NOT NULL DEFAULT 100,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. CAKE DEFINITION CATALOG
CREATE TYPE cake_production_mode AS ENUM ('ready_now', 'made_to_order');

CREATE TABLE cakes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name VARCHAR(128) NOT NULL,
    slug VARCHAR(140) NOT NULL UNIQUE,
    description TEXT,
    production_mode cake_production_mode NOT NULL DEFAULT 'ready_now',
    lead_time_minutes INTEGER NOT NULL DEFAULT 0,
    base_price_centimes BIGINT NOT NULL,
    image_url TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. SIZE VARIANTS & SPECIFICATIONS
CREATE TABLE cake_sizes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    cake_id UUID NOT NULL REFERENCES cakes(id) ON DELETE CASCADE,
    label VARCHAR(64) NOT NULL,           -- e.g., '6-8 Servings (20cm)'
    price_delta_centimes BIGINT NOT NULL DEFAULT 0,
    sort_order SMALLINT NOT NULL DEFAULT 0
);

-- 4. SWEET ADD-ONS & COMPLIMENTS
CREATE TABLE bakery_extras (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id) ON DELETE CASCADE,
    name VARCHAR(64) NOT NULL,            -- e.g., 'Macaron Box (6 pcs)', 'Golden Sparkler'
    price_centimes BIGINT NOT NULL,
    is_in_stock BOOLEAN NOT NULL DEFAULT TRUE
);

-- 5. CUSTOMER IDENTITY RECORD
CREATE TABLE customers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    phone VARCHAR(20) NOT NULL UNIQUE,
    full_name VARCHAR(100),
    commune VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. ORDER TRANSACTION LEDGER
CREATE TYPE order_status AS ENUM (
    'placed',
    'negotiating',
    'baking',
    'ready',
    'out_for_delivery',
    'delivered',
    'cancelled',
    'declined'
);

CREATE TYPE fulfillment_type AS ENUM ('delivery', 'pickup');

CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    order_number BIGSERIAL UNIQUE,
    customer_id UUID NOT NULL REFERENCES customers(id),
    bakery_id UUID NOT NULL REFERENCES bakeries(id),
    cake_id UUID NOT NULL REFERENCES cakes(id),
    size_id UUID NOT NULL REFERENCES cake_sizes(id),
    
    fulfillment fulfillment_type NOT NULL,
    delivery_address TEXT,
    delivery_fee_centimes BIGINT NOT NULL DEFAULT 0,
    
    cake_price_centimes BIGINT NOT NULL,
    extras_price_centimes BIGINT NOT NULL DEFAULT 0,
    total_price_centimes BIGINT NOT NULL,
    platform_fee_centimes BIGINT NOT NULL, -- Sweeto 10% take
    
    cake_custom_text VARCHAR(100),         -- Inscription piped onto cake
    order_notes TEXT,
    
    status order_status NOT NULL DEFAULT 'placed',
    delivery_pin CHAR(4) NOT NULL,          -- 4-digit cryptographically generated PIN
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    responded_at TIMESTAMPTZ,
    ready_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ
);

-- 7. SELECTED EXTRAS PER ORDER
CREATE TABLE order_selected_extras (
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    extra_id UUID NOT NULL REFERENCES bakery_extras(id),
    price_at_order_centimes BIGINT NOT NULL,
    PRIMARY KEY (order_id, extra_id)
);

-- 8. DRIVER DISPATCH TOKENS (EPHEMERAL DISPATCH LINK)
CREATE TABLE driver_dispatch_tokens (
    token_hash VARCHAR(64) PRIMARY KEY, -- SHA-256 hash of random 32-byte secret
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL,
    claimed_at TIMESTAMPTZ
);

-- 9. BAKERY AUDIT & SLA LEDGER
CREATE TABLE bakery_sla_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    bakery_id UUID NOT NULL REFERENCES bakeries(id),
    order_id UUID NOT NULL REFERENCES orders(id),
    elapsed_seconds INTEGER NOT NULL,
    points_awarded INTEGER NOT NULL,
    logged_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

---

## 4. Sweeto Shared Core Specification (Rust Crate: `sweeto-shared`)

The `sweeto-shared` crate holds deterministic business logic, state machines, and wire definitions without pulling in database or platform-specific bindings.

### 4.1 Currency & Pricing Engine
To guarantee zero arithmetic loss across all interfaces:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Money(u64); // Stored in Algerian Centimes

impl Money {
    pub const fn from_centimes(c: u64) -> Self { Self(c) }
    pub const fn from_dzd(d: u64) -> Self { Self(d * 100) }
    
    pub const fn centimes(self) -> u64 { self.0 }
    pub const fn dzd(self) -> u64 { self.0 / 100 }

    pub fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    /// Calculate percentage commission, rounding up to prevent undercutting revenue.
    pub fn calculate_fee(self, pct: u32) -> Self {
        if pct == 0 {
            Self(0)
        } else {
            Self((self.0 * (pct as u64) + 99) / 100)
        }
    }
}
```

### 4.2 Strict State Machine Transitions

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Placed,
    Negotiating,
    Baking,
    Ready,
    OutForDelivery,
    Delivered,
    Cancelled,
    Declined,
}

#[derive(Debug, Clone, Copy)]
pub enum OrderEvent {
    BakeryContactCustomer,
    BakeryAcceptAndBake,
    BakeryMarkReady,
    DriverPickup,
    DriverConfirmDeliveryWithPin,
    CustomerCancel,
    BakeryDecline,
}

impl OrderStatus {
    pub fn transition(self, event: OrderEvent) -> Result<Self, &'static str> {
        match (self, event) {
            (OrderStatus::Placed, OrderEvent::BakeryContactCustomer) => Ok(OrderStatus::Negotiating),
            (OrderStatus::Placed | OrderStatus::Negotiating, OrderEvent::BakeryAcceptAndBake) => Ok(OrderStatus::Baking),
            (OrderStatus::Baking, OrderEvent::BakeryMarkReady) => Ok(OrderStatus::Ready),
            (OrderStatus::Ready, OrderEvent::DriverPickup) => Ok(OrderStatus::OutForDelivery),
            (OrderStatus::OutForDelivery, OrderEvent::DriverConfirmDeliveryWithPin) => Ok(OrderStatus::Delivered),
            
            // Cancellations are rejected once physical production has commenced
            (OrderStatus::Placed | OrderStatus::Negotiating, OrderEvent::CustomerCancel) => Ok(OrderStatus::Cancelled),
            (OrderStatus::Placed | OrderStatus::Negotiating, OrderEvent::BakeryDecline) => Ok(OrderStatus::Declined),
            
            _ => Err("Illegal transition: Order state cannot progress along the requested vector"),
        }
    }
}
```

---

## 5. Bakery App & Catalog Management Rules

1. **Delivery Capability Toggle:**
   The bakery mobile app features a global toggle: `delivery_enabled: bool`.
   - When toggled **Off**, checkout for all cakes from this bakery dynamically disables the delivery selector in the customer interface. The customer is informed: *"Pick-up Only from Bakery Premises"*.
   - When toggled **On**, the bakery's configured flat rate (`delivery_fee_dzd`) is automatically computed in the customer cart summary.

2. **Add-on Sweetness Layer:**
   When adding a cake, the bakery configures:
   - Base Price
   - Sizes (`Name`, `Price Delta`)
   - Pre-configured Bakery Extras (`id`, `name`, `price`) toggled on or off per cake listing.

---

## 6. Minimal Dispatch Architecture (Driver Logistics)

To avoid forcing third-party drivers or independent courier fleets to install an App Store / Play Store binary:

1. **Tokenized Link Generation:**
   When a bakery sets an order to `Ready`, their interface provides a single action: **"Dispatch Courier"**.
   This generates an authenticated, short-lived HTTPS token link:
   `https://sweeto.dz/d/c8f2a170b2...`

2. **Driver Web Interface Capabilities:**
   - **View Route Details:** Bakery Pickup Address & Customer Drop-off location.
   - **Direct Navigation Links:** Native `geo:` and Google Maps / Yandex links.
   - **Contact Links:** `tel:` links to customer and bakery.
   - **Hand-off Gate:** Numerical keypad accepting the customer's 4-digit secret PIN. Entering the correct PIN updates the order status to `Delivered` in real-time.

---

## 7. Security, Resiliency & Deployment Plan

### 7.1 Single-Server VPS Topology (Zero-Budget Bootstrap)

- **Target OS:** Ubuntu 24.04 LTS or Fedora Linux on a standard VPS (2 vCPU, 2-4GB RAM).
- **Reverse Proxy:** Caddy Server (Automated Let's Encrypt SSL, HTTP/3, Brotli/Gzip compression).
- **Database:** PostgreSQL container with volume mount backed up daily via `pg_dump` cron scripts.
- **Application Binary:** Static Rust Axum binary supervised via `systemd`.
- **Media Storage:** Local `/var/sweeto/uploads` volume behind authenticated CDN cache with in-memory thumbnail generation using the `image` crate (800x800 and 390x390 WebP).

### 7.2 Rate Limiting & Abuse Prevention
- Algerian Phone Authentication: Phone validation regex conforming to Algerian telecoms (`^(05|06|07)[0-9]{8}$` or `^\+213[567][0-9]{8}$`).
- Ephemeral OTP verification rate-limited to 3 attempts per phone per 15 minutes.
