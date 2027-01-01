# Data Models Reference

> **Purpose:** Defines the exact JSON structure sent and received by every API endpoint. Every struct in the Rust backend should have a corresponding entry here, and vice versa.

> **Naming Convention:** PascalCase for top-level objects (e.g., `UserResponse`), camelCase for nested properties (e.g., `phoneNumber`).

---

## ✅ Core Structs (Shared by All)

### `UserRequest` — Sign-In / Sign-Up Payload
```json
{
  "phone": "+213555123456",
  "full_name": "Ali Bakery"
}
```

### `UserResponse` — What the Client Receives
```json
{
  "id": "11111111-1111-1111-1111-111111111111",
  "phone": "+213555123456",
  "full_name": "Ali Bakery",
  "user_type": "bakery",
  "created_at": "2026-12-20T19:33:13+01:00"
}
```

### `CodeInitiationRequest` — OTP Trigger
```json
{
  "phone": "+213555123456"
}
```

### `CodeVerificationRequest` — OTP Check
```json
{
  "phone": "+213555123456",
  "code": "1234"
}
```

### `CakeItem` — Catalog Entry
```json
{
  "id": "11111111-1111-1111-1111-111111111111",
  "name": "Classic Birthday Cake",
  "description": "Vanilla sponge with strawberries",
  "base_price_centimes": 150000,
  "image_url": "https://example.com/cakes/1.jpg"
}
```

### `OrderCreateRequest` — New Order Payload
```json
{
  "customer_id": "11111111-1111-1111-1111-111111111111",
  "bakery_id": "22222222-2222-2222-2222-222222222222",
  "cake_id": "33333333-3333-3333-3333-333333333333",
  "custom_text": "Happy Birthday!",
  "delivery_pin": "5678"
}
```

### `OrderResponse` — Order Confirmation
```json
{
  "id": "11111111-1111-1111-1111-111111111111",
  "status": "pending",
  "total_price_centimes": 150000,
  "created_at": "2026-12-20T19:33:13+01:00",
  "custom_text": "Happy Birthday!"
}
```

---

*Missing a model? Add it here in the same format and update the endpoint docs.*