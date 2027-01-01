//! SQL translation layer for DbCommand structs.
//!
//! Validates data strictly, then generates parameterized SQL using sqlx.
//! The API never sees raw SQL strings - only Rust structs and query parameters.
//! ID type: i64 (BIGSERIAL) instead of UUID.

use crate::Id; // Our i64 type alias
use sqlx::PgPool;
use sweeto_shared::{
    CreateBakeryCommand, CreateCakeCommand, CreateOrderCommand, DbCommand, DbCommandResult,
    DeliveryMethod, FulfillmentType,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TranslationError {
    #[error("Invalid command variant: {0}")]
    InvalidCommandVariant(String),
    #[error("Validation failed: {0}")]
    ValidationError(String),
    #[error("Database error: {0}")]
    DatabaseError(String),
}

/// Translates a DbCommand into SQL and executes it via sqlx.
/// The SQL is never exposed to the caller - only results are returned.
pub async fn translate_and_execute(
    pool: &PgPool,
    command: DbCommand,
) -> Result<DbCommandResult, TranslationError> {
    match command {
        DbCommand::CreateBakery(cmd) => translate_create_bakery(pool, cmd).await,
        DbCommand::CreateCake(cmd) => translate_create_cake(pool, cmd).await,
        DbCommand::CreateOrder(cmd) => translate_create_order(pool, cmd).await,
        other => Err(TranslationError::InvalidCommandVariant(format!(
            "{:?}",
            other
        ))),
    }
}

/// Translate and execute a CREATE BAKERY command
async fn translate_create_bakery(
    pool: &PgPool,
    cmd: CreateBakeryCommand,
) -> Result<DbCommandResult, TranslationError> {
    // ---- STRICT VALIDATION BEFORE SQL GENERATION ----
    validate_bakery_command(&cmd)?;

    // ---- PARAMETERIZED SQL via sqlx (API never sees this string) ----
    let row = sqlx::query_as(
        r#"INSERT INTO bakeries (name, phone, address, commune, is_verified, delivery_enabled, delivery_fee_centimes, free_delivery_above_centimes)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id, name, phone, address, commune, is_verified,
                     delivery_enabled, delivery_fee_centimes, free_delivery_above_centimes, created_at, updated_at"#
    )
    .bind(cmd.name)
    .bind(cmd.phone)
    .bind(cmd.address)
    .bind(cmd.commune)
    .bind(cmd.is_verified)
    .bind(cmd.delivery_enabled)
    .bind(cmd.delivery_fee_centimes as i64)
    .bind(cmd.free_delivery_above_centimes.map(|f| f as i64))
    .fetch_one(pool)
    .await
    .map_err(|e| TranslationError::DatabaseError(e.to_string()))?;

    Ok(DbCommandResult {
        status: "success".to_string(),
        message: "Bakery created successfully".to_string(),
        data: Some(format!("Bakery '{}' created with ID {}", cmd.name, row.id)),
        warnings: None,
    })
}

/// Translate and execute a CREATE CAKE command
async fn translate_create_cake(
    pool: &PgPool,
    cmd: CreateCakeCommand,
) -> Result<DbCommandResult, TranslationError> {
    // Validation
    validate_cake_command(&cmd)?;

    // Parameterized SQL via sqlx
    let row = sqlx::query_as(
        r#"INSERT INTO cakes (bakery_id, name, description, image_url, is_ready_now, lead_time_minutes, base_price_centimes, is_active)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id, bakery_id, name, description, image_url, is_ready_now,
                     lead_time_minutes, base_price_centimes, is_active, created_at, updated_at"#
    )
    .bind(cmd.bakery_id)
    .bind(cmd.name)
    .bind(cmd.description)
    .bind(cmd.image_url)
    .bind(cmd.is_ready_now)
    .bind(cmd.lead_time_minutes)
    .bind(cmd.base_price_centimes as i64)
    .bind(cmd.is_active)
    .fetch_one(pool)
    .await
    .map_err(|e| TranslationError::DatabaseError(e.to_string()))?;

    Ok(DbCommandResult {
        status: "success".to_string(),
        message: "Cake created successfully".to_string(),
        data: Some(format!("Cake '{}' created with ID {}", cmd.name, row.id)),
        warnings: None,
    })
}

/// Translate and execute a CREATE ORDER command
async fn translate_create_order(
    pool: &PgPool,
    cmd: CreateOrderCommand,
) -> Result<DbCommandResult, TranslationError> {
    // Validation
    validate_order_command(&cmd)?;

    // Parameterized SQL via sqlx
    let row = sqlx::query_as(
        r#"INSERT INTO orders (customer_id, bakery_id, cake_id, size_id,
                   chosen_at, responded_at, baking_started_at, ready_at, delivery_started_at, delivered_at,
                   status, total_price_centimes, platform_fee_centimes, delivery_method, delivery_fee_centimes, delivery_address,
                   cake_custom_text, order_notes, customer_extra_ids,
                   created_at, updated_at)
           VALUES ($1, $2, $3, $4, NOW(), NULL, NULL, NULL, NULL, NULL,
                   'placed', $5, $6, $7, $8, NULL, NULL, $9, NOW(), NOW())
           RETURNING id, order_number, customer_id, bakery_id, cake_id, size_id,
                     status, total_price_centimes, platform_fee_centimes, delivery_method, delivery_fee_centimes, delivery_address,
                     cake_custom_text, order_notes, created_at"#
    )
    .bind(cmd.customer_id)
    .bind(cmd.bakery_id)
    .bind(cmd.cake_id)
    .bind(cmd.size_id)
    .bind(cmd.total_price_centimes as i64)
    .bind(cmd.platform_fee_centimes as i64)
    .bind(cmd.delivery_method as i32)
    .bind(cmd.cake_price_centimes as i64)
    .bind(cmd.custom_message)
    .bind(cmd.customer_extra_ids)
    .fetch_one(pool)
    .await
    .map_err(|e| TranslationError::DatabaseError(e.to_string()))?;

    Ok(DbCommandResult {
        status: "success".to_string(),
        message: "Order created successfully".to_string(),
        data: Some(format!(
            "Order {} created with ID {}",
            row.order_number.unwrap_or(0),
            row.id
        )),
        warnings: None,
    })
}

// ============================================================
// Strict Validation Functions
// These run BEFORE any SQL is generated.
// If validation fails, SQL is never generated or executed.

/// Strict validation of bakery command data
fn validate_bakery_command(cmd: &CreateBakeryCommand) -> Result<(), TranslationError> {
    // ---- Name non-empty check ----
    if cmd.name.trim().is_empty() {
        return Err(TranslationError::ValidationError(
            "Bakery name cannot be empty".to_string(),
        ));
    }
    if cmd.name.len() > 128 {
        return Err(TranslationError::ValidationError(
            "Bakery name exceeds 128 characters".to_string(),
        ));
    }

    // ---- Commune non-empty check ----
    if cmd.commune.trim().is_empty() {
        return Err(TranslationError::ValidationError(
            "Commune cannot be empty".to_string(),
        ));
    }
    if cmd.commune.len() > 64 {
        return Err(TranslationError::ValidationError(
            "Commune exceeds 64 characters".to_string(),
        ));
    }

    // ---- Delivery fee must be non-negative ----
    if cmd.delivery_fee_centimes > 1_000_000_000 {
        // 1 billion centimes = 10 million DZD
        return Err(TranslationError::ValidationError(
            "Delivery fee seems unreasonably large".to_string(),
        ));
    }

    // ---- Free delivery threshold validation (if provided) ----
    if let Some(threshold) = cmd.free_delivery_above_centimes {
        if threshold > cmd.delivery_fee_centimes {
            return Err(TranslationError::ValidationError(
                "Free delivery threshold cannot exceed delivery fee".to_string(),
            ));
        }
        if threshold > 1_000_000_000 {
            return Err(TranslationError::ValidationError(
                "Free delivery threshold seems unreasonably large".to_string(),
            ));
        }
    }

    Ok(())
}

/// Validation for cake command
fn validate_cake_command(cmd: &CreateCakeCommand) -> Result<(), TranslationError> {
    // ---- Bakery ID must be valid (non-zero) ----
    if cmd.bakery_id == Id::default() {
        // Id = i64, default() = 0
        return Err(TranslationError::ValidationError(
            "Invalid bakery_id: ID is 0".to_string(),
        ));
    }

    // ---- Name non-empty check ----
    if cmd.name.trim().is_empty() {
        return Err(TranslationError::ValidationError(
            "Cake name cannot be empty".to_string(),
        ));
    }
    if cmd.name.len() > 128 {
        return Err(TranslationError::ValidationError(
            "Cake name exceeds 128 characters".to_string(),
        ));
    }

    // ---- Base price validation ----
    if cmd.base_price_centimes > 1_000_000_000_000 {
        // 1 trillion centimes
        return Err(TranslationError::ValidationError(
            "Base price seems unreasonably large".to_string(),
        ));
    }

    // ---- Lead time validation (if provided) ----
    if let Some(lead_time) = cmd.lead_time_minutes {
        if lead_time > 1440 {
            // More than 24 hours
            return Err(TranslationError::ValidationError(
                "Lead time cannot exceed 1440 minutes (24 hours)".to_string(),
            ));
        }
    }

    Ok(())
}

/// Validation for order command
fn validate_order_command(cmd: &CreateOrderCommand) -> Result<(), TranslationError> {
    // ---- Customer ID must be valid (non-zero) ----
    if cmd.customer_id == Id::default() {
        return Err(TranslationError::ValidationError(
            "Invalid customer_id: ID is 0".to_string(),
        ));
    }

    // ---- Bakery ID must be valid (non-zero) ----
    if cmd.bakery_id == Id::default() {
        return Err(TranslationError::ValidationError(
            "Invalid bakery_id: ID is 0".to_string(),
        ));
    }

    // ---- Cake ID must be valid (non-zero) ----
    if cmd.cake_id == Id::default() {
        return Err(TranslationError::ValidationError(
            "Invalid cake_id: ID is 0".to_string(),
        ));
    }

    // ---- Fulfillment type validation ----
    let fulfillment_valid = matches!(
        cmd.fulfillment,
        FulfillmentType::Delivery | FulfillmentType::Pickup
    );
    if !fulfillment_valid {
        return Err(TranslationError::ValidationError(
            "Invalid fulfillment type".to_string(),
        ));
    }

    // ---- Delivery address required for delivery method ----
    let needs_address = matches!(cmd.fulfillment, FulfillmentType::Delivery);
    if needs_address
        && cmd
            .delivery_address
            .as_ref()
            .map_or(true, |a| a.trim().is_empty())
    {
        return Err(TranslationError::ValidationError(
            "Delivery address is required for delivery fulfillment type".to_string(),
        ));
    }

    if let Some(addr) = &cmd.delivery_address {
        if addr.len() > 500 {
            return Err(TranslationError::ValidationError(
                "Delivery address exceeds 500 characters".to_string(),
            ));
        }
    }

    // ---- Price validations (all u64, always non-negative, but validate ranges) ----
    if cmd.cake_price_centimes > 1_000_000_000_000 {
        return Err(TranslationError::ValidationError(
            "Cake price seems unreasonably large".to_string(),
        ));
    }
    if cmd.extras_price_centimes > 1_000_000_000 {
        return Err(TranslationError::ValidationError(
            "Extras price seems unreasonably large".to_string(),
        ));
    }
    if cmd.total_price_centimes > 1_000_000_000_000 {
        return Err(TranslationError::ValidationError(
            "Total price seems unreasonably large".to_string(),
        ));
    }
    if cmd.platform_fee_centimes > 1_000_000_000 {
        return Err(TranslationError::ValidationError(
            "Platform fee seems unreasonably large".to_string(),
        ));
    }

    // ---- Extra IDs validation ----
    for extra_id in &cmd.customer_extra_ids {
        if extra_id == &Id::default() {
            return Err(TranslationError::ValidationError(
                "One of the extra IDs is 0 (invalid)".to_string(),
            ));
        }
    }

    Ok(())
}
