# API Errors Reference

> **Purpose:** Every error the Sweeto API can return is listed here, along with its HTTP status code, error code (for client parsing), message, and example payload. This ensures consistent error handling across the frontend (PWA + Bakery Portal).

> **Standard Error Format:**
> ```json
> {
>   "error": {
>     "code": "ERR_CODE_HERE",
>     "message": "Human-readable explanation",
>     "details": { /* optional extra context */ }
>   }
> }
> ```

---

## 🔢 Error Code Schema

| HTTP Code | Error Code | When It Happens | Example Response |
|-----------|------------|-----------------|------------------|
| `400` | `BAD_REQUEST` | Missing required field, wrong type, invalid phone format, validation failure. | `{ "error": { "code": "BAD_REQUEST", "message": "Phone number must start with +213" } }` |
| `401` | `UNAUTHENTICATED` | Missing `Authorization` header, invalid/expired token, code mismatch. | `{ "error": { "code": "UNAUTHENTICATED", "message": "Invalid or missing session token" } }` |
| `403` | `FORBIDDEN` | Token is valid, but user lacks role (e.g., customer trying bakery-only endpoint). | `{ "error": { "code": "FORBIDDEN", "message": "Customers cannot access bakery orders" } }` |
| `404` | `NOT_FOUND` | Requested resource (order/user/cake) does not exist. | `{ "error": { "code": "NOT_FOUND", "message": "Order 1234-5678 not found" } }` |
| `422` | `UNPROCESSABLE_ENTITY` | Input is valid format, but business logic blocked it (order already accepted, cake unavailable). | `{ "error": { "code": "UNPROCESSABLE_ENTITY", "message": "This cake is currently unavailable" } }` |
| `429` | `TOO_MANY_REQUESTS` | Rate limit exceeded (per-phone OTP or per-IP API). | `{ "error": { "code": "TOO_MANY_REQUESTS", "message": "Try again in 1 minute" } }` |
| `500` | `INTERNAL_ERROR` | Unexpected bug, database crash, migration failure. Logs sent to monitoring. | `{ "error": { "code": "INTERNAL_ERROR", "message": "Something went wrong on our end" } }` |

---

## 📋 Detailed Error List

### 1. Validation Errors (400)

| Error Code | Field | Condition |
|------------|-------|-----------|
| `PHONE_FORMAT_INVALID` | `phone` | Does not start with `+213` or contains non-digits after country code. |
| `CODE_LENGTH_INVALID` | `code` | OTP is not exactly 4 digits. |
| `MISSING_REQUIRED_FIELD` | Various | A required JSON field (e.g., `cake_id`) was not sent. |
| `INVALID_USER_TYPE` | `user_type` | Value is not `customer`, `bakery`, or `admin`. |

### 2. Authentication Errors (401 / 403)

| Error Code | Situation |
|------------|-----------|
| `TOKEN_MISSING` | No `Authorization` header sent. |
| `TOKEN_MALFORMED` | Header present but not `Bearer <jwt>`. |
| `TOKEN_EXPIRED` | JWT or session token past its `exp` claim. |
| `TOKEN_INVALID_SIGNATURE` | Token signed with wrong key. |
| `USER_ROLE_MISMATCH` | Customer trying `/bakery/orders` or bakery trying customer-only route. |

### 3. Business Logic Errors (422)

| Error Code | Situation |
|------------|-----------|
| `ORDER_ALREADY_ACCEPTED` | Bakery tries to `accept` an order already in `accepted` status. |
| `CAKE_UNAVAILABLE` | Cake `is_available` is `false` or `bakery_id` mismatch. |
| `ORDER_NOT_PENDING` | Customer tries to cancel/modify an order not in `pending` status. |
| `PIN_MISMATCH` | Delivered PIN does not match the order's stored PIN. |

### 4. Not Found (404)

| Error Code | Resource |
|------------|----------|
| `USER_NOT_FOUND` | Phone number has no associated account. |
| `ORDER_NOT_FOUND` | Given `order_id` has no rows in the `orders` table. |
| `CAKE_NOT_FOUND` | Given `cake_id` has no rows in the `cakes` table. |

### 5. Server Errors (500)

| Error Code | Situation |
|------------|-----------|
| `DB_CONNECTION_FAILED` | Pool could not connect to PostgreSQL. |
| `QUERY_EXECUTION_FAILED` | An `sqlx` query panicked or returned an error. |
| `MIGRATION_PENDING` | API started but database schema is outdated. |

---

## 🛠️ Global Error Handler (Rust Axum)

> **Location:** `sweeto-api/src/error_handler.rs` (to be created)

This middleware wraps every route and ensures the response body *always* follows the `ErrorResponse` format above, even for panics.

```rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json},
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
struct ErrorResponse {
    error: ErrorPayload,
}

#[derive(Serialize)]
struct ErrorPayload {
    code: String,
    message: String,
    // details: Option<serde_json::Value>,
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR, // Will be overridden by the specific error
            Json(self),
        )
            .into_response()
    }
}

// Example usage inside a route handler:
// fn my_handler() -> Result<Json<UserResponse>, AppError> {
//     // ... logic
//     Ok(Json(UserResponse { ... }))
// }

// // Middleware or error map:
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Internal("Database error".into())
    }
}
```

---

*Whenever you add a new error case, add it to this file and the corresponding `AppError` enum variant in the Rust code. Keep this file version-controlled alongside the endpoint docs.*
