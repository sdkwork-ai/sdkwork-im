-- sdkwork:migration
-- id: 0028_im_commit_journal_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_commit_journal with the scoped 1:1 payload detail row
--   and backfill existing journal payloads while keeping the legacy hot-row
--   payload column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_commit_journal_detail (
    partition_key TEXT NOT NULL,
    commit_offset BIGINT NOT NULL,
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    event_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_commit_journal_detail
        PRIMARY KEY (partition_key, commit_offset),
    CONSTRAINT fk_im_commit_journal_detail_event
        FOREIGN KEY (partition_key, commit_offset)
        REFERENCES im_commit_journal (partition_key, commit_offset)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_commit_journal_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_commit_journal_detail (
    partition_key,
    commit_offset,
    tenant_id,
    organization_id,
    event_id,
    payload_json,
    created_at
)
SELECT
    journal.partition_key,
    journal.commit_offset,
    journal.tenant_id,
    journal.organization_id,
    journal.event_id,
    journal.payload_json,
    journal.created_at
FROM im_commit_journal AS journal
WHERE NOT EXISTS (
    SELECT 1
    FROM im_commit_journal_detail AS detail
    WHERE detail.partition_key = journal.partition_key
      AND detail.commit_offset = journal.commit_offset
)
ON CONFLICT (partition_key, commit_offset) DO NOTHING;

COMMIT;
