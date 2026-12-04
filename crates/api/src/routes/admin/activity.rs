//! What happened on the platform: the audit trail and model usage with its cost.

use axum::Json;
use axum::extract::State;
use chrono::{Duration, Utc};
use mimorya_agent::decision::JEV_PROVIDER;
use mimorya_agent::llm::{JEV_PRICES, JEV_PRICES_READ_ON, JEV_PRICES_SOURCE};
use mimorya_db::repositories::audit::{AuditQuery, list_audit};
use mimorya_db::repositories::usage::usage_summary;
use serde::Deserialize;
use validator::Validate;

use crate::app::AppState;
use crate::contract::admin::{
    AuditEntry, AuditLog, EscalationSpending, JevPrice, OperatorModelPrice, UsageRow, UsageSummary,
};
use crate::http::{ApiResult, Query, iso};
use crate::plugins::Auth;
use crate::services::admin::escalation_budget;

#[derive(Deserialize, Validate)]
pub struct AuditParams {
    #[validate(range(min = 1, max = 500))]
    limit: Option<i64>,
    #[validate(range(min = 1))]
    before: Option<i64>,
}

pub async fn audit(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(params): Query<AuditParams>,
) -> ApiResult<Json<AuditLog>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide("audit:read")?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let rows = list_audit(
        &mut tx,
        AuditQuery {
            limit: Some(params.limit.unwrap_or(100)),
            before_id: params.before,
            run_id: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(AuditLog {
        entries: rows
            .iter()
            .map(AuditEntry::from_row)
            .collect::<anyhow::Result<_>>()?,
    }))
}

#[derive(Deserialize, Validate)]
pub struct UsageParams {
    #[validate(range(min = 1, max = 366))]
    days: Option<i64>,
}

pub async fn usage(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(params): Query<UsageParams>,
) -> ApiResult<Json<UsageSummary>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide("usage:read")?;
    let since = Utc::now() - Duration::days(params.days.unwrap_or(30));
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let rows = usage_summary(&mut tx, since).await?;
    let escalation = escalation_budget(&mut tx).await?;
    tx.commit().await?;
    let jev_used = rows.iter().any(|row| row.provider == JEV_PROVIDER);
    let jev_prices = if jev_used || state.llm.decision_config().jev_allowed {
        JEV_PRICES
            .iter()
            .map(|(model, price)| JevPrice {
                model: (*model).to_string(),
                input_per_mtok: price.input_per_mtok,
                output_per_mtok: price.output_per_mtok,
                read_on: JEV_PRICES_READ_ON.to_string(),
                source: JEV_PRICES_SOURCE.to_string(),
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(Json(UsageSummary {
        since: iso(&since),
        rows: rows
            .iter()
            .map(UsageRow::from_row)
            .collect::<anyhow::Result<_>>()?,
        escalation: escalation.map(|(budget_micros, spending)| EscalationSpending {
            budget_micros,
            spent_micros: spending.spent_micros,
            month_start: iso(&spending.month_start),
        }),
        jev_prices,
        operator_prices: operator_prices(&state),
        sets_hourly_cost: access.holds("settings:manage"),
    }))
}

/// The prices the operator gave for other models (ADR-243), every one: a
/// company reads what its costs were counted at before it chooses them.
fn operator_prices(state: &AppState) -> Vec<OperatorModelPrice> {
    let prices = state.llm.prices().operator();
    prices
        .iter()
        .map(|priced| {
            let tier = priced.price.first_tier();
            OperatorModelPrice {
                model: priced.model.clone(),
                input_per_mtok: tier.input_per_mtok,
                output_per_mtok: tier.output_per_mtok,
                cache_read_per_mtok: tier.cache_read_per_mtok,
                cache_write_per_mtok: tier.cache_write_per_mtok,
            }
        })
        .collect()
}
