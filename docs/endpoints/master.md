# API Endpoints Master

> **Purpose:** A complete catalog of every route in the Sweeto API. Each entry documents the method, path, authentication requirements, request/response models, and example success/error payloads.

> **Prefix:** All endpoints below assume the base URL `https://<host>/api/v1`.

---

## 🔐 Authentication Routes

### `POST /auth/initiate`
> **Description:** Sends an OTP (one-time password) to the user's phone number. Triggers the SMS flow (via Twilio or local gateway).
> **Auth:** None (public endpoint).
> **Request Body:** `CodeInitiationRequest`
> **Success Response:** `202 Accepted`
> ```json
> { "message": "OTP sent to +213555123456" }
> ```
> **Error Responses:**
> - `400 Bad Request`: Invalid phone format.
> - `429 Too Many Requests`: Rate limited per phone number.

### `POST /auth/verify`
> **Description:** Verifies the OTP code received by the user. Upon success, issues a session/JWT token.
> **Auth:** None (public endpoint).
> **Request Body:** `CodeVerificationRequest`
> **Success Response:** `200 OK`
> ```json
> { "token": "eyJhbGciOiJ...", "user": { "id": "...", "user_type": "bakery" } }
> ```
> **Error Responses:**
> - `400 Bad Request`: Invalid or expired code.
> - `401 Unauthorized`: Code mismatch.

---

## 🛒 Customer-Facing Routes

### `GET /cakes`
> **Description:** Fetches the available cakes from all active bakeries. Filters by wilaya/commune if provided.
> **Auth:** None (public endpoint — cakes are catalog items).
> **Query Parameters:**
> - `wilaya` (optional): Filter by Algerian wilaya.
> - `commune` (optional): Filter by commune within wilaya.
> - `page` (optional, default 1): Pagination.
> - `limit` (optional, default 20): Items per page.
> **Success Response:** `200 OK`
> ```json
> {
>   "cakes": [{ /* CakeItem */ }, { /* CakeItem */ }],
>   "total": 42,
>   "page": 1,
>   "pages": 3
> }
> ```
> **Error Responses:** `500` on database failure.

### `POST /orders`
> **Description:** Creates a new cake order. This is the entry point for the tri-party workflow.
> **Auth:** **Required**. Bearer token from verified OTP session.
> **Request Body:** `OrderCreateRequest`
> **Success Response:** `201 Created`
> ```json
> { "order_id": "11111111-1111-1111-1111-111111111111", "status": "pending" }
> ```
> **Error Responses:**
> - `400 Bad Request`: Invalid cake ID, missing fields, or cake unavailable.
> - `401 Unauthorized`: Missing or invalid session token.
> - `422 Unprocessable Entity`: Business logic failed (e.g., bakery closed).

### `GET /orders/my`
> **Description:** Lists all orders for the authenticated customer.
> **Auth:** **Required**.
> **Success Response:** `200 OK` (array of `OrderResponse` summaries).
> **Error Responses:** `401`/`403`.

### `GET /orders/:orderId`
> **Description:** Fetches a single order's full details (including custom text, status timeline).
> **Auth:** **Required** (owner or bakery staff).
> **Success Response:** `200 OK` (`OrderResponse` full detail).
> **Error Responses:** `404` if not found, `401`/`403`.

---

## 👨‍🍳 Bakery Portal Routes

### `POST /bakery/signin`
> **Description:** Bakery staff sign-in (separate from customer OTP). May use phone-based OTP or internal credentials.
> **Auth:** None.
> **Request Body:** `{ "phone": "+213555123456" }`
> **Success:** Issues a bakery-specific session token.

### `GET /bakery/orders`
> **Description:** Lists all orders assigned to this bakery (status: pending, accepted, etc.).
> **Auth:** **Required** (Bakery token).
> **Query:** `status` (optional filter).
> **Success:** Array of order summaries.

### `PATCH /bakery/orders/:orderId/accept`
> **Description:** Bakery accepts an incoming order. Updates status from `pending` to `accepted` and starts the 10-min SLA timer.
> **Auth:** **Required**.
> **Success:** `200 OK` updated order snapshot.
> **Error:** `400` if already accepted, `404` if not found.

### `PATCH /bakery/orders/:orderId/deliver`
> **Description:** Bakery marks order as delivered. Generates the 4-digit PIN link for WhatsApp dispatch.
> **Auth:** **Required**.
> **Request Body:** `{ "pin": "5678" }`
> **Success:** `200 OK` with delivery confirmation.

---

## ⚙︣ System & Utility Routes

### `GET /health`
> **Description:** Simple health check for load balancers / Docker/K8s.
> **Auth:** None.
> **Success:** `200 OK` `{ "status": "ok" }`

---

*Endpoints marked **Required** require a valid `Authorization: Bearer <token>` header. Tokens are issued upon OTP verification (`POST /auth/verify`).*

---

*If you add a new route, please add it to this file and the corresponding handler in the Rust `axum` router.*