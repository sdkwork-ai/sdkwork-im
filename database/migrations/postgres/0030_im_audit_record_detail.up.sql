-- sdkwork:migration
-- id: 0030_im_audit_record_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_audit_records with the scoped 1:1 payload detail row and
--   backfill existing audit payloads while keeping the legacy hot-row payload
--   column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_audit_records_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    audit_seq BIGINT NOT NULL CHECK (audit_seq > 0),
    payload TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_audit_records_detail
        PRIMARY KEY (tenant_id, organization_id, audit_seq),
    CONSTRAINT fk_im_audit_records_detail_record
        FOREIGN KEY (tenant_id, organization_id, audit_seq)
        REFERENCES im_audit_records (tenant_id, organization_id, audit_seq)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_audit_records_detail_payload_size CHECK (
        payload IS NULL OR octet_length(payload) <= 131072
    )
);

INSERT INTO im_audit_records_detail (
    tenant_id,
    organization_id,
    audit_seq,
    payload,
    created_at
)
SELECT
    record.tenant_id,
    record.organization_id,
    record.audit_seq,
    record.payload,
    record.created_at
FROM im_audit_records AS record
WHERE NOT EXISTS (
    SELECT 1
    FROM im_audit_records_detail AS detail
    WHERE detail.tenant_id = record.tenant_id
      AND detail.organization_id = record.organization_id
      AND detail.audit_seq = record.audit_seq
)
ON CONFLICT (tenant_id, organization_id, audit_seq) DO NOTHING;

COMMIT;
