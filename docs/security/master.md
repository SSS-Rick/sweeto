# Security & Authentication Flow

> **Purpose:** Documents the complete user authentication journey for Sweeto v1, from phone entry to protected route access. This flow is designed for Algeria's mobile-first landscape, where phone numbers are the primary identity token.

> **Note:** We are using **Phone-OTP + Session Tokens** (not immediately JWT-only), allowing us to validate users against the live database on each request without stateless JWT verification overhead.

---

## 📱 User Authentication Flow (Customer)

```mermaid
flowchart TD
    A[Customer Opens App] --> B[Enter Phone Number]
    B --> C[POST /auth/initiate]
    C -->|SMS Sent| D[User Receives 4-digit Code]
    D --> E[POST /auth/verify {phone, code}]
    E -->|Valid Code| F[Server Validates via sqlx]
    F -->|Success| G[Issue Session Token (JWT or Opaque)]
    G --> H[Store Token in Client (Memory/HTTP-only Cookie)]
    H --> I[User Navigates App]
    I -->|Request to Protected Route| J[Axum Middleware Checks Token]
    J -->|Valid| K[Fetch User from DB using Token Payload]
    K -->|User Found| L[Serve Protected Data]
    K -->|Invalid/Expired| M[Return 401 Unauthorized]
    M -->|Refresh| G
```

### Step-by-Step Walkthrough

1.  **`POST /auth/initiate`**
    - **Input:** `{ "phone": "+213555123456" }`
    - **Action:** Server generates a random 4-digit code, stores it in Redis/DB with a 5-minute TTL, and triggers the SMS gateway (Twilio/Algérian provider).
    - **Response:** `202 Accepted` with a message ID or "sent" status.

2.  **`POST /auth/verify`**
    - **Input:** `{ "phone": "+213555123456", "code": "1234" }`
    - **Action:** Server queries the DB/Redis for a matching code. If found and not expired:
      - Looks up or creates the `users` row (phone is unique).
      - Generates a **Session Token** (JWT or signed opaque string).
      - Returns the token and user metadata.
    - **Response:** `200 OK` with token + user.

3.  **Protected Routes (Axum Middleware)**
    - Every protected route requires: `Authorization: Bearer <token>`
    - Middleware decodes the token, extracts the `user_id`.
    - Runs: `sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1", user_id).fetch_one(pool)`
    - If the row exists → allow request. If not → `401 Unauthorized`.

---

## 👨‍🍳 Bakery Authentication

> **Note:** Bakeries may use a similar OTP flow, or an internal username/password if preferred. For v1, we will reuse the same phone-OTP system but mark the `user_type` as `bakery`.

- `POST /bakery/signin` → Initiates OTP for bakery phone.
- Upon verification, returns a **Bakery Token** scoped to that user's `bakeries.user_id`.

---

## 🔒 Security Principles

| Principle | Implementation |
|-----------|----------------|
| **Input Validation** | All JSON payloads validated via `serde` + `validator` crate. Reject malformed types early. |
| **SQL Injection Prevention** | Use `sqlx` query binding (`$1`, `$2`). Never concatenate user input into raw SQL strings. |
| **Rate Limiting** | Per-phone OTP initiation: max 3 attempts per 10 mins. Per-IP general API: 100 req/min. |
| **HTTPS Only** | All API traffic MUST be over TLS. Never send phone codes over plain HTTP. |
| **Token Scoping** | Tokens contain `user_id` and `user_type`. Middleware checks `user_type` matches the route's expected role (customer vs bakery). |
| **Passwords (Future)** | If we add password login later, use Argon2 via the `argon2` crate. Never store plain text. |

---

## 📡 SMS Gateway (Integration Point)

> **To be configured in `.env`:**
> - `SMS_PROVIDER`: `twilio` | `algermob` | `local_gateway`
> - `TWILIO_ACCOUNT_SID`, `TWILIO_AUTH_TOKEN`, `TWILIO_FROM_NUMBER` (the DZ number your account uses)
> - `REDIS_URL` (for OTP code storage with expiry)

> **Example Payload to Twilio:**
> ```json
> {
>   "to": "+213555123456",
>   "body": "Your Sweeto verification code is: 1234. Valid for 5 minutes.",
>   "from": "+15551234567" // Your Twilio DID
> }
> ```

---

*If you modify this flow, update both `docs/security/` and the Rust `axum` middleware in `sweeto-api/src/`.*