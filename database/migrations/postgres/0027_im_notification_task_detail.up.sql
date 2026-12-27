-- sdkwork:migration
-- id: 0027_im_notification_task_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_notification_tasks with the scoped 1:1 payload detail
--   row and backfill existing notification payloads while keeping the legacy
--   hot-row payload column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_notification_tasks_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    notification_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_notification_tasks_detail
        PRIMARY KEY (tenant_id, organization_id, notification_id),
    CONSTRAINT fk_im_notification_tasks_detail_task
        FOREIGN KEY (tenant_id, organization_id, notification_id)
        REFERENCES im_notification_tasks (tenant_id, organization_id, notification_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_notification_tasks_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 262144
    )
);

INSERT INTO im_notification_tasks_detail (
    tenant_id,
    organization_id,
    notification_id,
    payload_json,
    created_at,
    updated_at
)
SELECT
    task.tenant_id,
    task.organization_id,
    task.notification_id,
    task.payload_json,
    task.created_at,
    task.updated_at
FROM im_notification_tasks AS task
WHERE NOT EXISTS (
    SELECT 1
    FROM im_notification_tasks_detail AS detail
    WHERE detail.tenant_id = task.tenant_id
      AND detail.organization_id = task.organization_id
      AND detail.notification_id = task.notification_id
)
ON CONFLICT (tenant_id, organization_id, notification_id) DO NOTHING;

COMMIT;
