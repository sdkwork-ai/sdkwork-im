//! PostgreSQL implementation of [`OutboxStore`] trait.
//!
//! Implements distributed outbox pattern with FOR UPDATE SKIP LOCKED.

use im_platform_contracts::{
    ContractError, OutboxEventClaim, OutboxEventRecord, OutboxPublishStatus,
    OutboxScopeDiscoveryRequest, OutboxStore,
};

use crate::{
    PostgresJournalPool, now_rfc3339, postgres_jsonb_payload, postgres_pool_client,
    postgres_timestamptz, postgres_unavailable, run_postgres_io,
};

/// PostgreSQL implementation of [`OutboxStore`].
#[derive(Clone)]
pub struct PostgresOutboxStore {
    pool: PostgresJournalPool,
}

impl PostgresOutboxStore {
    pub fn from_pool(pool: PostgresJournalPool) -> Self {
        Self { pool }
    }
}

// SQL constants

const ENQUEUE_SQL: &str = r#"
with inserted as (
    insert into im_outbox_events (
        tenant_id, organization_id, outbox_id, aggregate_type, aggregate_id,
        event_id, event_type, payload_json, payload_hash, publish_status,
        attempt_count, available_at, created_at, updated_at
    ) values ($1, $2, $3, $4, $5, $6, $7, $8::jsonb, $9, $10, $11, $12, $13, $14)
    returning tenant_id, organization_id, outbox_id, payload_json, created_at
)
insert into im_outbox_events_detail (
    tenant_id, organization_id, outbox_id, payload_json, created_at
)
select tenant_id, organization_id, outbox_id, payload_json, created_at
from inserted
where inserted.tenant_id = $1 and inserted.organization_id = $2
"#;

/// In-transaction variant of [`ENQUEUE_SQL`] used by coordinated writers that
/// enqueue outbox evidence inside a caller-owned journal transaction. The
/// `on conflict do nothing` clause absorbs idempotent replays of an already
/// enqueued `event_id`/`outbox_id` instead of aborting the surrounding
/// transaction; callers decide whether a conflict is an error via the
/// returned [`OutboxEnqueueOutcome`].
pub(crate) const ENQUEUE_ON_TRANSACTION_SQL: &str = r#"
with inserted as (
    insert into im_outbox_events (
        tenant_id, organization_id, outbox_id, aggregate_type, aggregate_id,
        event_id, event_type, payload_json, payload_hash, publish_status,
        attempt_count, available_at, created_at, updated_at
    ) values ($1, $2, $3, $4, $5, $6, $7, $8::jsonb, $9, $10, $11, $12, $13, $14)
    on conflict do nothing
    returning tenant_id, organization_id, outbox_id, payload_json, created_at
)
insert into im_outbox_events_detail (
    tenant_id, organization_id, outbox_id, payload_json, created_at
)
select tenant_id, organization_id, outbox_id, payload_json, created_at
from inserted
where inserted.tenant_id = $1 and inserted.organization_id = $2
"#;

/// Outcome of an in-transaction outbox enqueue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutboxEnqueueOutcome {
    /// A new pending outbox row was inserted.
    Inserted,
    /// The insert was absorbed by `on conflict do nothing`: an outbox row
    /// with the same `outbox_id` or `event_id` already exists.
    IdentityConflict,
}

/// Enqueues one outbox event on a caller-owned PostgreSQL transaction.
///
/// This is the shared in-transaction enqueue authority: coordinated writers
/// (message post persistence, the Space governance write authority) call it so
/// journal rows, normalized state, and outbox evidence commit or roll back as
/// one database unit. The caller owns `commit`/`rollback`.
pub fn enqueue_outbox_event_on_transaction(
    txn: &mut r2d2_postgres::postgres::Transaction<'_>,
    event: &OutboxEventRecord,
) -> Result<OutboxEnqueueOutcome, ContractError> {
    let payload_json = postgres_jsonb_payload(event.payload_json.as_str())?;
    let attempt_count_i32 = i32::try_from(event.attempt_count).map_err(|_| {
        ContractError::Invalid(
            "durable outbox attempt count exceeds the PostgreSQL INTEGER range".into(),
        )
    })?;
    let available_at = postgres_timestamptz(event.available_at.as_str(), "available_at")?;
    let created_at = postgres_timestamptz(event.created_at.as_str(), "created_at")?;
    let updated_at = postgres_timestamptz(event.updated_at.as_str(), "updated_at")?;
    let params: &[&(dyn postgres::types::ToSql + Sync)] = &[
        &event.tenant_id,
        &event.organization_id,
        &event.outbox_id,
        &event.aggregate_type,
        &event.aggregate_id,
        &event.event_id,
        &event.event_type,
        &payload_json,
        &event.payload_hash,
        &event.publish_status.as_str(),
        &attempt_count_i32,
        &available_at,
        &created_at,
        &updated_at,
    ];
    match txn.execute(ENQUEUE_ON_TRANSACTION_SQL, params) {
        Ok(1) => Ok(OutboxEnqueueOutcome::Inserted),
        Ok(0) => Ok(OutboxEnqueueOutcome::IdentityConflict),
        Ok(_) => Err(ContractError::Unavailable(
            "postgres journal durable outbox enqueue returned an invalid row count".into(),
        )),
        Err(error) => Err(postgres_unavailable("durable outbox enqueue", error)),
    }
}

const CLAIM_PENDING_SQL: &str = r#"
with candidates as materialized (
    select event.tenant_id, event.organization_id, event.outbox_id, event.aggregate_type,
        event.aggregate_id, event.event_id, event.event_type, detail.payload_json,
        event.payload_hash, event.publish_status, event.attempt_count,
        event.available_at, event.published_at, event.created_at, event.updated_at
    from im_outbox_events as event
    inner join im_outbox_events_detail as detail
        on detail.tenant_id = event.tenant_id
       and detail.organization_id = event.organization_id
       and detail.outbox_id = event.outbox_id
    where event.tenant_id = $1 and event.organization_id = $2
        and event.aggregate_type = $3
        and event.publish_status = 'pending' and event.available_at <= $5
    order by event.available_at, event.outbox_id
    for update of event skip locked
    limit $6
), claimed as (
    update im_outbox_events as event
    set available_at = $4, updated_at = $5
    from candidates as candidate
    where event.tenant_id = candidate.tenant_id
        and event.organization_id = candidate.organization_id
        and event.outbox_id = candidate.outbox_id
        and event.publish_status = 'pending'
        and event.available_at = candidate.available_at
    returning event.tenant_id, event.organization_id, event.outbox_id,
        event.available_at as lease_expires_at
)
select candidate.tenant_id, candidate.organization_id, candidate.outbox_id,
    candidate.aggregate_type, candidate.aggregate_id, candidate.event_id,
    candidate.event_type, candidate.payload_json::text, candidate.payload_hash,
    candidate.publish_status, candidate.attempt_count, candidate.available_at,
    candidate.published_at, candidate.created_at, candidate.updated_at,
    claimed.lease_expires_at
from candidates as candidate
join claimed using (tenant_id, organization_id, outbox_id)
order by candidate.available_at, candidate.outbox_id
"#;

const MARK_PUBLISHED_SQL: &str = r#"
update im_outbox_events
set publish_status = 'published', published_at = $5, updated_at = $5,
    retention_until = $5::timestamptz + make_interval(secs => $6)
where tenant_id = $1 and organization_id = $2 and outbox_id = $3
    and publish_status = 'pending' and available_at = $4
"#;

const MARK_PUBLISHED_DIRECT_SQL: &str = r#"
update im_outbox_events
set publish_status = 'published', published_at = $4, updated_at = $4,
    retention_until = $4::timestamptz + make_interval(secs => $5)
where tenant_id = $1 and organization_id = $2 and outbox_id = $3
    and publish_status = 'pending'
"#;

const MARK_FAILED_SQL: &str = r#"
UPDATE im_outbox_events
SET
    attempt_count = attempt_count + 1,
    publish_status = CASE
        WHEN attempt_count + 1 >= $6 THEN 'failed'
        ELSE 'pending'
    END,
    available_at = CASE
        WHEN attempt_count + 1 >= $6 THEN available_at
        ELSE $5::timestamptz + make_interval(secs => LEAST(300, POWER(2, LEAST(attempt_count, 8)::int))::int)
    END,
    retention_until = CASE
        WHEN attempt_count + 1 >= $6 THEN $5::timestamptz + make_interval(secs => $7)
        ELSE retention_until
    END,
    updated_at = $5,
    last_error = $8
WHERE tenant_id = $1 AND organization_id = $2 AND outbox_id = $3
    AND publish_status = 'pending' AND available_at = $4
"#;

const OUTBOX_FAILURE_REASON_MAX_CHARS: usize = 2000;

fn bounded_failure_reason(reason: &str) -> String {
    reason
        .chars()
        .take(OUTBOX_FAILURE_REASON_MAX_CHARS)
        .collect()
}

const OUTBOX_MAX_ATTEMPTS_ENV: &str = "SDKWORK_IM_OUTBOX_MAX_ATTEMPTS";
const OUTBOX_MAX_ATTEMPTS_DEFAULT: i32 = 10;

fn resolve_outbox_max_attempts() -> i32 {
    std::env::var(OUTBOX_MAX_ATTEMPTS_ENV)
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(OUTBOX_MAX_ATTEMPTS_DEFAULT)
}

/// How long a published outbox row survives for evidence before the
/// retention scheduler purges it. Default: 7 days.
const OUTBOX_PUBLISHED_RETENTION_SECS_ENV: &str = "SDKWORK_IM_OUTBOX_PUBLISHED_RETENTION_SECS";
const OUTBOX_PUBLISHED_RETENTION_SECS_DEFAULT: i32 = 7 * 24 * 60 * 60;

/// How long a terminal failed outbox row survives for operator replay
/// before the retention scheduler purges it. Default: 30 days.
const OUTBOX_FAILED_RETENTION_SECS_ENV: &str = "SDKWORK_IM_OUTBOX_FAILED_RETENTION_SECS";
const OUTBOX_FAILED_RETENTION_SECS_DEFAULT: i32 = 30 * 24 * 60 * 60;

fn resolve_outbox_retention_secs(env: &str, default_secs: i32) -> i32 {
    std::env::var(env)
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default_secs)
}

fn resolve_outbox_published_retention_secs() -> i32 {
    resolve_outbox_retention_secs(
        OUTBOX_PUBLISHED_RETENTION_SECS_ENV,
        OUTBOX_PUBLISHED_RETENTION_SECS_DEFAULT,
    )
}

fn resolve_outbox_failed_retention_secs() -> i32 {
    resolve_outbox_retention_secs(
        OUTBOX_FAILED_RETENTION_SECS_ENV,
        OUTBOX_FAILED_RETENTION_SECS_DEFAULT,
    )
}

const READ_BY_EVENT_ID_SQL: &str = r#"
select event.tenant_id, event.organization_id, event.outbox_id, event.aggregate_type,
    event.aggregate_id, event.event_id, event.event_type, detail.payload_json::text,
    event.payload_hash, event.publish_status, event.attempt_count, event.available_at,
    event.published_at, event.created_at, event.updated_at
from im_outbox_events as event
inner join im_outbox_events_detail as detail
    on detail.tenant_id = event.tenant_id
   and detail.organization_id = event.organization_id
   and detail.outbox_id = event.outbox_id
where event.tenant_id = $1 and event.organization_id = $2 and event.event_id = $3
"#;

const COUNT_PENDING_SQL: &str = r#"
select count(*) from im_outbox_events
where tenant_id = $1 and organization_id = $2 and publish_status = 'pending'
"#;

const LIST_PENDING_SCOPES_SQL: &str = r#"
/* sdkwork:cross-organization-operation=outbox-scope-discovery */
select tenant_id, organization_id
from im_outbox_events
where publish_status = 'pending' and available_at <= $1
    and aggregate_type = $2
    and ($4 = '' or (tenant_id, organization_id) > ($4, $5))
group by tenant_id, organization_id
order by tenant_id, organization_id
limit $3
"#;

const RETRY_FAILED_SQL: &str = r#"
update im_outbox_events
set publish_status = 'pending', attempt_count = 0, available_at = $4,
    published_at = null, updated_at = $4
where tenant_id = $1 and organization_id = $2 and outbox_id = $3
    and publish_status = 'failed'
"#;

fn row_to_record(row: &postgres::Row) -> OutboxEventRecord {
    let status_str: String = row.get(9);
    let available_at: chrono::DateTime<chrono::Utc> = row.get(11);
    let published_at: Option<chrono::DateTime<chrono::Utc>> = row.get(12);
    let created_at: chrono::DateTime<chrono::Utc> = row.get(13);
    let updated_at: chrono::DateTime<chrono::Utc> = row.get(14);
    OutboxEventRecord {
        tenant_id: row.get(0),
        organization_id: row.get(1),
        outbox_id: row.get(2),
        aggregate_type: row.get(3),
        aggregate_id: row.get(4),
        event_id: row.get(5),
        event_type: row.get(6),
        payload_json: row.get(7),
        payload_hash: row.get(8),
        publish_status: OutboxPublishStatus::from_str(&status_str)
            .unwrap_or(OutboxPublishStatus::Pending),
        attempt_count: row.get::<_, i32>(10) as u32,
        available_at: available_at.to_rfc3339(),
        published_at: published_at.map(|dt| dt.to_rfc3339()),
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    }
}

impl OutboxStore for PostgresOutboxStore {
    fn enqueue(&self, event: OutboxEventRecord) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "enqueue")?;
            let attempt_count_i32 = event.attempt_count as i32;
            let payload_json = postgres_jsonb_payload(event.payload_json.as_str())?;
            let available_at = postgres_timestamptz(event.available_at.as_str(), "available_at")?;
            let created_at = postgres_timestamptz(event.created_at.as_str(), "created_at")?;
            let updated_at = postgres_timestamptz(event.updated_at.as_str(), "updated_at")?;
            let params: &[&(dyn postgres::types::ToSql + Sync)] = &[
                &event.tenant_id,
                &event.organization_id,
                &event.outbox_id,
                &event.aggregate_type,
                &event.aggregate_id,
                &event.event_id,
                &event.event_type,
                &payload_json,
                &event.payload_hash,
                &event.publish_status.as_str(),
                &attempt_count_i32,
                &available_at,
                &created_at,
                &updated_at,
            ];
            let result = client.execute(ENQUEUE_SQL, params);
            match result {
                Ok(_) => Ok(()),
                Err(error) => {
                    if error.code() == Some(&postgres::error::SqlState::UNIQUE_VIOLATION) {
                        Err(ContractError::Conflict("event already enqueued".into()))
                    } else {
                        Err(postgres_unavailable("enqueue", error))
                    }
                }
            }
        })
    }

    fn claim_pending(
        &self,
        tenant_id: &str,
        organization_id: &str,
        aggregate_type: &str,
        batch_size: usize,
        lease_duration: std::time::Duration,
    ) -> Result<Vec<OutboxEventClaim>, ContractError> {
        if batch_size == 0 {
            return Ok(Vec::new());
        }
        if lease_duration.is_zero() {
            return Err(ContractError::Invalid(
                "outbox claim lease_duration must be greater than zero".into(),
            ));
        }
        let pool = self.pool.clone();
        let tenant_id = tenant_id.to_owned();
        let organization_id = organization_id.to_owned();
        let aggregate_type = aggregate_type.to_owned();
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        let lease_delta = chrono::Duration::from_std(lease_duration).map_err(|_| {
            ContractError::Invalid("outbox claim lease_duration is out of range".into())
        })?;
        let lease_expires_at = now + lease_delta;
        let limit = i64::try_from(batch_size)
            .map_err(|_| ContractError::Invalid("outbox claim batch_size is too large".into()))?;
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "claim_pending")?;
            let rows = client
                .query(
                    CLAIM_PENDING_SQL,
                    &[
                        &tenant_id,
                        &organization_id,
                        &aggregate_type,
                        &lease_expires_at,
                        &now,
                        &limit,
                    ],
                )
                .map_err(|error| postgres_unavailable("claim_pending", error))?;
            Ok(rows.iter().map(row_to_claim).collect())
        })
    }

    fn mark_published(&self, claim: &OutboxEventClaim) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        let tenant_id = claim.event.tenant_id.clone();
        let organization_id = claim.event.organization_id.clone();
        let outbox_id = claim.event.outbox_id.clone();
        let lease_expires_at =
            postgres_timestamptz(claim.lease_expires_at.as_str(), "lease_expires_at")?;
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        let retention_secs = f64::from(resolve_outbox_published_retention_secs());
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "mark_published")?;
            let affected_rows = client
                .execute(
                    MARK_PUBLISHED_SQL,
                    &[
                        &tenant_id,
                        &organization_id,
                        &outbox_id,
                        &lease_expires_at,
                        &now,
                        &retention_secs,
                    ],
                )
                .map_err(|error| postgres_unavailable("mark_published", error))?;
            require_claim_transition("mark_published", affected_rows)
        })
    }

    fn mark_published_direct(
        &self,
        tenant_id: &str,
        organization_id: &str,
        outbox_id: &str,
    ) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        let tenant_id = tenant_id.to_owned();
        let organization_id = organization_id.to_owned();
        let outbox_id = outbox_id.to_owned();
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "mark_published_direct")?;
            let retention_secs = f64::from(resolve_outbox_published_retention_secs());
            let affected_rows = client
                .execute(
                    MARK_PUBLISHED_DIRECT_SQL,
                    &[
                        &tenant_id,
                        &organization_id,
                        &outbox_id,
                        &now,
                        &retention_secs,
                    ],
                )
                .map_err(|error| postgres_unavailable("mark_published_direct", error))?;
            if affected_rows == 0 {
                // The relay already claimed and published the row, or the row
                // never existed; either way the direct path must not fail the
                // message send.
                return Ok(());
            }
            Ok(())
        })
    }

    fn mark_failed(&self, claim: &OutboxEventClaim, reason: &str) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        let tenant_id = claim.event.tenant_id.clone();
        let organization_id = claim.event.organization_id.clone();
        let outbox_id = claim.event.outbox_id.clone();
        let lease_expires_at =
            postgres_timestamptz(claim.lease_expires_at.as_str(), "lease_expires_at")?;
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        let last_error = bounded_failure_reason(reason);
        let max_attempts = resolve_outbox_max_attempts();
        let retention_secs = f64::from(resolve_outbox_failed_retention_secs());
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "mark_failed")?;
            let affected_rows = client
                .execute(
                    MARK_FAILED_SQL,
                    &[
                        &tenant_id,
                        &organization_id,
                        &outbox_id,
                        &lease_expires_at,
                        &now,
                        &max_attempts,
                        &retention_secs,
                        &last_error,
                    ],
                )
                .map_err(|error| postgres_unavailable("mark_failed", error))?;
            require_claim_transition("mark_failed", affected_rows)
        })
    }

    fn read_by_event_id(
        &self,
        tenant_id: &str,
        organization_id: &str,
        event_id: &str,
    ) -> Result<Option<OutboxEventRecord>, ContractError> {
        let pool = self.pool.clone();
        let tenant_id = tenant_id.to_owned();
        let organization_id = organization_id.to_owned();
        let event_id = event_id.to_owned();
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "read_by_event_id")?;
            let row = client
                .query_opt(
                    READ_BY_EVENT_ID_SQL,
                    &[&tenant_id, &organization_id, &event_id],
                )
                .map_err(|error| postgres_unavailable("read_by_event_id", error))?;
            Ok(row.map(|r| row_to_record(&r)))
        })
    }

    fn count_pending(&self, tenant_id: &str, organization_id: &str) -> Result<u64, ContractError> {
        let pool = self.pool.clone();
        let tenant_id = tenant_id.to_owned();
        let organization_id = organization_id.to_owned();
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "count_pending")?;
            let row = client
                .query_one(COUNT_PENDING_SQL, &[&tenant_id, &organization_id])
                .map_err(|error| postgres_unavailable("count_pending", error))?;
            let count: i64 = row.get(0);
            Ok(count as u64)
        })
    }

    fn retry_failed(
        &self,
        tenant_id: &str,
        organization_id: &str,
        outbox_id: &str,
    ) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        let tenant_id = tenant_id.to_owned();
        let organization_id = organization_id.to_owned();
        let outbox_id = outbox_id.to_owned();
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "retry_failed")?;
            client
                .execute(
                    RETRY_FAILED_SQL,
                    &[&tenant_id, &organization_id, &outbox_id, &now],
                )
                .map_err(|error| postgres_unavailable("retry_failed", error))?;
            Ok(())
        })
    }

    fn discover_pending_scopes(
        &self,
        request: OutboxScopeDiscoveryRequest<'_>,
    ) -> Result<Vec<(String, String)>, ContractError> {
        let context = request.context();
        let actor_kind = context.actor_kind().as_str();
        let actor_id = context.actor_id();
        let trace_id = context.trace_id();
        let pool = self.pool.clone();
        let aggregate_type = request.aggregate_type().to_owned();
        let audit_aggregate_type = aggregate_type.clone();
        let now = postgres_timestamptz(&now_rfc3339(), "now")?;
        let limit = i64::try_from(request.limit())
            .map_err(|_| ContractError::Invalid("outbox scope limit is too large".into()))?;
        let (after_tenant, after_organization) = request.after().unwrap_or(("", ""));
        let after_tenant = after_tenant.to_owned();
        let after_organization = after_organization.to_owned();
        let result: Result<Vec<(String, String)>, ContractError> = run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "list_pending_scopes")?;
            let rows = client
                .query(
                    LIST_PENDING_SCOPES_SQL,
                    &[
                        &now,
                        &aggregate_type,
                        &limit,
                        &after_tenant,
                        &after_organization,
                    ],
                )
                .map_err(|error| postgres_unavailable("list_pending_scopes", error))?;
            Ok(rows
                .iter()
                .map(|row| (row.get::<_, String>(0), row.get::<_, String>(1)))
                .collect())
        });
        match &result {
            Ok(scopes) => tracing::info!(
                target: "sdkwork.im.security",
                event = "im.outbox_scope_discovery.operation_completed",
                actor_kind,
                actor_id,
                trace_id,
                outcome = "succeeded",
                aggregate_type = %audit_aggregate_type,
                scope_count = scopes.len(),
                "cross-organization outbox scope discovery completed"
            ),
            Err(error) => tracing::warn!(
                target: "sdkwork.im.security",
                event = "im.outbox_scope_discovery.operation_completed",
                actor_kind,
                actor_id,
                trace_id,
                outcome = "failed",
                aggregate_type = %audit_aggregate_type,
                error = ?error,
                "cross-organization outbox scope discovery failed"
            ),
        }
        result
    }
}

fn row_to_claim(row: &postgres::Row) -> OutboxEventClaim {
    let event = row_to_record(row);
    let lease_expires_at: chrono::DateTime<chrono::Utc> = row.get(15);
    OutboxEventClaim {
        event,
        lease_expires_at: lease_expires_at.to_rfc3339(),
    }
}

fn require_claim_transition(operation: &str, affected_rows: u64) -> Result<(), ContractError> {
    if affected_rows == 1 {
        Ok(())
    } else {
        Err(ContractError::Conflict(format!(
            "{operation} rejected because the outbox claim expired or changed"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalized_sql(sql: &str) -> String {
        sql.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase()
    }

    #[test]
    fn mark_failed_persists_a_bounded_failure_reason() {
        let sql = normalized_sql(MARK_FAILED_SQL);
        assert!(sql.contains("last_error = $8"));

        let short = bounded_failure_reason("redis publish timeout");
        assert_eq!(short, "redis publish timeout");

        let long = "x".repeat(OUTBOX_FAILURE_REASON_MAX_CHARS + 500);
        let bounded = bounded_failure_reason(long.as_str());
        assert_eq!(bounded.chars().count(), OUTBOX_FAILURE_REASON_MAX_CHARS);
    }

    #[test]
    fn pending_claim_is_atomic_domain_scoped_and_leased() {
        let sql = normalized_sql(CLAIM_PENDING_SQL);

        assert!(sql.contains("aggregate_type = $3"));
        assert!(sql.contains("for update of event skip locked"));
        assert!(sql.contains("update im_outbox_events"));
        assert!(sql.contains("returning"));
        assert!(sql.contains("available_at = $4"));
        assert!(sql.contains("inner join im_outbox_events_detail as detail"));
        assert!(sql.contains("detail.payload_json::text"));
    }

    #[test]
    fn publish_transition_is_fenced_by_pending_status_and_lease() {
        let sql = normalized_sql(MARK_PUBLISHED_SQL);

        assert!(sql.contains("publish_status = 'pending'"));
        assert!(sql.contains("available_at = $4"));
        assert!(sql.contains("retention_until = $5::timestamptz + make_interval(secs => $6)"));
    }

    #[test]
    fn direct_publish_sets_row_retention() {
        let sql = normalized_sql(MARK_PUBLISHED_DIRECT_SQL);

        assert!(sql.contains("retention_until = $4::timestamptz + make_interval(secs => $5)"));
    }

    #[test]
    fn terminal_failure_sets_row_retention() {
        let sql = normalized_sql(MARK_FAILED_SQL);

        assert!(sql.contains("when attempt_count + 1 >= $6 then $5::timestamptz + make_interval(secs => $7)"));
    }

    #[test]
    fn failure_transition_is_fenced_by_pending_status_and_lease() {
        let sql = normalized_sql(MARK_FAILED_SQL);

        assert!(sql.contains("publish_status = 'pending'"));
        assert!(sql.contains("available_at = $4"));
    }

    #[test]
    fn pending_scope_discovery_is_domain_scoped() {
        let sql = normalized_sql(LIST_PENDING_SCOPES_SQL);

        assert!(sql.contains("aggregate_type = $2"));
    }

    #[test]
    fn retry_failed_makes_the_event_immediately_claimable() {
        let sql = normalized_sql(RETRY_FAILED_SQL);

        assert!(sql.contains("available_at = $4"));
        assert!(sql.contains("published_at = null"));
        assert!(sql.contains("attempt_count = 0"));
        assert!(sql.contains("publish_status = 'failed'"));
    }
}
