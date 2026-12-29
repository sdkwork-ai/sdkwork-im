-- sdkwork:migration
-- id: 0053_im_realtime_subscription_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_realtime_subscriptions with the scoped 1:1 subscription
--   payload detail row and backfill existing subscription JSON arrays while
--   keeping the legacy hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_realtime_subscriptions_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    client_route_scope_key TEXT NOT NULL,
    subscriptions_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_realtime_subscriptions_detail
        PRIMARY KEY (tenant_id, organization_id, client_route_scope_key),
    CONSTRAINT fk_im_realtime_subscriptions_detail_subscription
        FOREIGN KEY (tenant_id, organization_id, client_route_scope_key)
        REFERENCES im_realtime_subscriptions (tenant_id, organization_id, client_route_scope_key)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_realtime_subscriptions_detail_payload_size CHECK (
        octet_length(subscriptions_json::text) <= 65536
    )
);

INSERT INTO im_realtime_subscriptions_detail (
    tenant_id,
    organization_id,
    client_route_scope_key,
    subscriptions_json,
    created_at,
    updated_at
)
SELECT
    subscription.tenant_id,
    subscription.organization_id,
    subscription.client_route_scope_key,
    subscription.subscriptions_json,
    subscription.created_at,
    subscription.updated_at
FROM im_realtime_subscriptions AS subscription
WHERE NOT EXISTS (
    SELECT 1
    FROM im_realtime_subscriptions_detail AS detail
    WHERE detail.tenant_id = subscription.tenant_id
      AND detail.organization_id = subscription.organization_id
      AND detail.client_route_scope_key = subscription.client_route_scope_key
)
ON CONFLICT (tenant_id, organization_id, client_route_scope_key) DO NOTHING;

COMMIT;
