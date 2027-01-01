# Sweeto API Documentation Master

> **Purpose:** This is the single source of truth for all API contracts, data formats, authentication, and error handling for the Sweeto backend (Rust/Axum + PostgreSQL). Keep it updated whenever routes, models, or schemas change.

---

## 🌐 Base URL
```
https://<your-domain-or-ip>/api/v1
```
*All endpoints prefix with `/api/v1`.*

---

## 📦 Request & Response Format
- **Content-Type:** `application/json` for all requests and responses.
- **Encoding:** UTF-8.
- **All timestamps:** ISO 8601 (`2026-12-20T19:33:13+01:00`) in UTC+1 (Algeria), stored as `timestamptz` in PostgreSQL.
- **Numerics:** Currency in **centimes** (1 DZD = 100 centimes). Avoid floating-point; use `i64` everywhere.
- **IDs:** UUIDv4 strings (standard RFC 4122 format).

---

## 🔐 Authentication
> **Current method: Phone-based OTP + Session Bearer token** (to be defined early in v1).

| Method | Location | Format | Example |
|--------|----------|--------|---------|
| OTP Initiation | `POST /auth/initiate` | JSON: `{ "phone": "+213555123456" }` | - |
| OTP Verification | `POST /auth/verify` | JSON: `{ "phone": "+213555123456", "code": "1234" }` | - |
| Session Token | `Authorization: Bearer <jwt_or_opaque>` | HTTP Header | `Authorization: Bearer eyJhbGciOiJ...` |

> *Note:* Tokens are issued after OTP verification. Each protected route must include this header. Tokens are validated via `sqlx` lookup against active sessions.

---

## 🚦 HTTP Status Code Conventions
| Code | Meaning | Usage |
|------|---------|-------|
| `200` | OK | Successful read/fetch |
| `201` | Created | Successful resource creation (`POST`) |
| `202` | Accepted | Request accepted for async processing |
| `400` | Bad Request | Invalid input format/missing required fields |
| `401` | Unauthenticated | Missing/invalid auth token |
| `403` | Forbidden | Authenticated but not authorized for this resource |
| `422` | Unprocessable Entity | Valid format, but business logic failed (e.g., order already accepted) |
| `429` | Too Many Requests | Rate-limited (per-IP or per-user) |
| `500` | Internal Server Error | Unexpected bug; logs sent to monitoring |

---

## 📁 Documentation Structure
This repo houses the full API spec in `docs/`. Each subfolder covers a specific domain:

| Folder | Contains |
|--------|----------|
| `models/` | JSON schema & Rust struct definitions for every request/response payload |
| `endpoints/` | Route definitions, method, path, required auth, success/error examples |
| `security/` | Full auth flow diagram, token format, middleware description |
| `errors/` | Error enums, example error responses, global error handler code |

---

## 🔗 Links to Detailed Docs
- **Data Models:** See `docs/models/master.md`
- **Endpoint Specs:** See `docs/endpoints/master.md`
- **Auth Flow:** See `docs/security/master.md`
- **Error Handling:** See `docs/errors/master.md`

---

*Last updated: 2026-12-20*
*Maintained by: SSS-Rick (Eva)*