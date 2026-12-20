//! SQLx queries for sweeto, using simpler query macros for offline-friendly builds.

use sqlx::PgPool;
use uuid::Uuid;

/// Represents a row from `bakeries` table.
#[derive(Debug, Clone)]
pub struct BakeryRow {
    pub id: Uuid,
    pub name: String,
    pub phone: String,
    pub address: String,
    pub commune: String,
    pub is_verified: bool,
    pub delivery_enabled: bool,
    pub delivery_fee_dzd: i32,
    pub free_delivery_above_dzd: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Create a bakery profile. Returns the new bakery's ID.
pub async fn create_bakery(pool: &PgPool, name: &str, phone: &str, address: &str, commune: &str) -> Result<Uuid, sqlx::Error> {
    let row: BakeryRow = sqlx::query_as(
        r#"INSERT INTO bakeries (name, phone, address, commune)
           VALUES ($1, $2, $3, $4)
           RETURNING id, name, phone, address, commune, is_verified,
                     delivery_enabled, delivery_fee_dzd, free_delivery_above_dzd,
                     created_at"#
    )
    .bind(name)
    .bind(phone)
    .bind(address)
    .bind(commune)
    .fetch_one(pool)
    .await?;
    Ok(row.id)
}

/// Fetch all active cakes on the marketplace.
pub async fn list_active_cakes(pool: &PgPool) -> Result<Vec<CakeRow>, sqlx::Error> {
    let rows = sqlx::query_as(
        r#"SELECT c.id, c.bakery_id, b.name AS bakery_name, c.name, c.description,
                  c.image_url, c.is_ready_now, c.lead_time_minutes, c.base_price_dzd
           FROM cakes c
           JOIN bakeries b ON b.id = c.bakery_id
           WHERE c.is_active = true
           ORDER BY b.name, c.name"#
    )
    .fetch_all(pool)
    .await?;

    let cakes = rows
        .into_iter()
        .map(|row| CakeRow {
            id: row.id,
            bakery_id: row.bakery_id,
            bakery_name: row.bakery_name,
            name: row.name,
            description: row.description,
            image_url: row.image_url,
            is_ready_now: row.is_ready_now,
            lead_time_minutes: row.lead_time_minutes,
            base_price_dzd: row.base_price_dzd,
        })
        .collect();
    Ok(cakes)
}

#[derive(Debug, Clone)]
pub struct CakeRow {
    pub id: Uuid,
    pub bakery_id: Uuid,
    pub bakery_name: String,
    pub name: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub is_ready_now: bool,
    pub lead_time_minutes: Option<i32>,
    pub base_price_dzd: i32,
}