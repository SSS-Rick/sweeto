//! Sweeto shared domain types.
//!
//! Pure logic + wire-serialisable models shared by the API and (later) the
//! client apps. No I/O lives here: the order state machine, money handling
//! and total computation are the testable heart of the business rules.

use serde::{Serialize, Deserialize};
use chrono::DateTime;

// ============================================================
// Wire-serializable IDs: using i64 instead of UUID
//! Using i64 (BIGINT) for IDs instead of UUIDs.
//! This works with PostgreSQL BIGSERIAL and reduces payload size.

/// Unique identifier type used throughout Sweeto.
/// Maps to PostgreSQL BIGSERIAL (auto-incrementing 64-bit integer).
pub type Id = u64;

/// Special value representing "no ID" (equivalent to UUID::nil() or 0)
pub const ID_NONE: Id = 0;

/// Top-level enum representing database operations API can request.
/// The API never sends SQL - only these command structs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DbCommand {
    ///////////////////// bakery bassed API calls //////////////////////////////////
    /// Create a new bakery profile
    CreateBakery(CreateBakeryCommand),
    /// Create a new cake
    CreateCake(CreateCakeCommand),
    /// Create new sweet
    CreateNewSweet(CreateNewSweetCommand),
    /// remove
    RemoveProduct(RemoveProduct),
    /// Create a new order
    CreateOrder(CreateOrderCommand),
    /// create new customer
    CreateCustomer(CreateCustomerCommand),
}

/// Command to create a bakery profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBakeryCommand {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub commune: String,
    pub is_verified: bool,
}

/// Command to add bakery extra sweets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraSweets {

}

/// Command to create a cake
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCakeCommand {
    pub bakery_id: Id,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    pub is_ready_now: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lead_time_minutes: Option<u64>,
    pub base_price_centimes: u64,
    pub is_active: bool,
}

/// Command to create an order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderCommand {
    pub customer_id: Id,
    pub bakery_id: Id,
    pub cake_id: Id,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_id: Option<Id>,
    pub fulfillment: FulfillmentType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cake_price_centimes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extras_price_centimes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_price_centimes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_fee_centimes: u64,
    pub delivery_method: DeliveryMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_message: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub customer_extra_ids: Vec<Id>,
}

/// Fulfillment type for orders
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FulfillmentType {
    Delivery,
    Pickup,
}

/// Delivery method enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryMethod {
    Delivery,
    Pickup,
}

// ============================================================
// Response from database operation

/// Result from a database operation, returned to the API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbCommandResult {
    pub status: String,
    pub message: String,
    /// Optional data - will omit if None/empty
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Any warnings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
}
