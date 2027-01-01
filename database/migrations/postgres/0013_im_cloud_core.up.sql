-- sdkwork:migration
-- id: 0013_im_cloud_core
-- engine: postgres
-- module: sdkwork-im
-- purpose: Add the application-scoped IM Cloud core schema (applications,
--   environments, credentials, application users/devices/sessions,
--   conversations, messages, read cursors, user sync events, usage, audit).
-- reversible: false
-- rollback: forward-fix (pre-launch greenfield tables; additive only)
-- transactional: true
-- lock: ACCESS EXCLUSIVE on each new table while it is created
-- lock_timeout: 5s
-- statement_timeout: 600s

-- IM Cloud core (pre-launch greenfield).
--
-- Isolation hierarchy: (tenant_id, organization_id) from the verified SDKWork
-- identity context, application_id (customer IM application), and environment.
-- Every table is application-environment scoped; application data never crosses
-- application or environment boundaries and never falls back to the owning
-- tenant/application when a scope value is missing.
--
-- organization_id carries the IAM login scope ('0' for a TENANT login) exactly
-- as required by DATABASE_SPEC DB089 and is part of every primary key.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '600s';

-- ---------------------------------------------------------------------------
-- 1. Applications
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_applications (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    app_key              TEXT NOT NULL,
    name                 TEXT NOT NULL,
    description          TEXT NOT NULL DEFAULT '',
    icon_url             TEXT,
    app_type             TEXT NOT NULL DEFAULT 'general',
    status               TEXT NOT NULL DEFAULT 'active',
    token_secret         TEXT NOT NULL,
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_by           TEXT NOT NULL DEFAULT '',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    disabled_at          TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_applications
        PRIMARY KEY (tenant_id, organization_id, application_id),
    CONSTRAINT uk_im_cloud_applications_key
        UNIQUE (tenant_id, organization_id, app_key),
    CONSTRAINT chk_im_cloud_applications_status
        CHECK (status IN ('active', 'disabled'))
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_applications_owner
    ON im_cloud_applications (tenant_id, organization_id, created_at DESC, application_id);

-- ---------------------------------------------------------------------------
-- 2. Application environments
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_application_environments (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    status               TEXT NOT NULL DEFAULT 'active',
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_application_environments
        PRIMARY KEY (tenant_id, organization_id, application_id, environment),
    CONSTRAINT chk_im_cloud_application_environments_name
        CHECK (environment IN ('development', 'test', 'production')),
    CONSTRAINT chk_im_cloud_application_environments_status
        CHECK (status IN ('active', 'disabled'))
);

-- ---------------------------------------------------------------------------
-- 3. Application credentials (client credentials and server keys)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_credentials (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    credential_id        TEXT NOT NULL,
    kind                 TEXT NOT NULL,
    name                 TEXT NOT NULL DEFAULT '',
    secret_prefix        TEXT NOT NULL,
    secret_hash          TEXT NOT NULL,
    scopes_json          JSONB NOT NULL DEFAULT '[]'::JSONB,
    status               TEXT NOT NULL DEFAULT 'active',
    created_by           TEXT NOT NULL DEFAULT '',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at         TIMESTAMPTZ,
    expires_at           TIMESTAMPTZ,
    revoked_at           TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_credentials
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, credential_id),
    CONSTRAINT uk_im_cloud_credentials_prefix UNIQUE (secret_prefix),
    CONSTRAINT chk_im_cloud_credentials_kind
        CHECK (kind IN ('client', 'server')),
    CONSTRAINT chk_im_cloud_credentials_status
        CHECK (status IN ('active', 'revoked'))
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_credentials_scope
    ON im_cloud_credentials
        (tenant_id, organization_id, application_id, environment, created_at DESC, credential_id);

-- ---------------------------------------------------------------------------
-- 4. Application end users (communication identities, not platform accounts)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_users (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    nickname             TEXT NOT NULL DEFAULT '',
    avatar_url           TEXT,
    gender               TEXT NOT NULL DEFAULT 'unknown',
    profile_json         JSONB NOT NULL DEFAULT '{}'::JSONB,
    custom_fields_json   JSONB NOT NULL DEFAULT '{}'::JSONB,
    tags_json            JSONB NOT NULL DEFAULT '[]'::JSONB,
    status               TEXT NOT NULL DEFAULT 'active',
    platform_user_id     TEXT,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_active_at       TIMESTAMPTZ,
    deactivated_at       TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_users
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, user_id),
    CONSTRAINT chk_im_cloud_users_status
        CHECK (status IN ('active', 'disabled', 'deactivated')),
    CONSTRAINT chk_im_cloud_users_user_id
        CHECK (char_length(user_id) BETWEEN 1 AND 128)
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_users_status
    ON im_cloud_users
        (tenant_id, organization_id, application_id, environment, status, created_at DESC, user_id);

-- ---------------------------------------------------------------------------
-- 5. Application user devices and sessions
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_devices (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    device_id            TEXT NOT NULL,
    device_name          TEXT NOT NULL DEFAULT '',
    device_type          TEXT NOT NULL DEFAULT 'unknown',
    os_version           TEXT NOT NULL DEFAULT '',
    client_version       TEXT NOT NULL DEFAULT '',
    push_token           TEXT,
    status               TEXT NOT NULL DEFAULT 'active',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_active_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at           TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_devices
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, user_id, device_id
        ),
    CONSTRAINT chk_im_cloud_devices_status
        CHECK (status IN ('active', 'revoked'))
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_devices_user
    ON im_cloud_devices
        (tenant_id, organization_id, application_id, environment, user_id, last_active_at DESC);

CREATE TABLE IF NOT EXISTS im_cloud_user_sessions (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    session_id           TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    device_id            TEXT NOT NULL,
    issued_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at           TIMESTAMPTZ NOT NULL,
    revoked_at           TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_user_sessions
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, session_id
        )
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_user_sessions_user
    ON im_cloud_user_sessions
        (tenant_id, organization_id, application_id, environment, user_id, device_id);

-- ---------------------------------------------------------------------------
-- 6. Conversations and members
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_conversations (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    conversation_type    TEXT NOT NULL,
    name                 TEXT NOT NULL DEFAULT '',
    avatar_url           TEXT,
    announcement         TEXT NOT NULL DEFAULT '',
    owner_user_id        TEXT,
    member_count         INTEGER NOT NULL DEFAULT 0,
    max_members          INTEGER NOT NULL DEFAULT 500,
    status               TEXT NOT NULL DEFAULT 'active',
    direct_key           TEXT,
    last_message_id      TEXT,
    last_message_seq     BIGINT NOT NULL DEFAULT 0,
    last_message_at      TIMESTAMPTZ,
    last_message_summary TEXT,
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_by           TEXT NOT NULL DEFAULT '',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    dissolved_at         TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_conversations
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, conversation_id),
    CONSTRAINT chk_im_cloud_conversations_type
        CHECK (conversation_type IN ('direct', 'group', 'system')),
    CONSTRAINT chk_im_cloud_conversations_status
        CHECK (status IN ('active', 'dissolved')),
    CONSTRAINT chk_im_cloud_conversations_members
        CHECK (member_count >= 0 AND max_members >= 1 AND last_message_seq >= 0)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_im_cloud_conversations_direct
    ON im_cloud_conversations
        (tenant_id, organization_id, application_id, environment, direct_key)
    WHERE direct_key IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_im_cloud_conversations_activity
    ON im_cloud_conversations
        (tenant_id, organization_id, application_id, environment, last_message_at DESC NULLS LAST,
         conversation_id);

CREATE TABLE IF NOT EXISTS im_cloud_conversation_members (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    role                 TEXT NOT NULL DEFAULT 'member',
    state                TEXT NOT NULL DEFAULT 'joined',
    nickname             TEXT,
    muted_until          TIMESTAMPTZ,
    invited_by           TEXT,
    joined_at            TIMESTAMPTZ,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_conversation_members
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, conversation_id, user_id
        ),
    CONSTRAINT chk_im_cloud_conversation_members_role
        CHECK (role IN ('owner', 'admin', 'member')),
    CONSTRAINT chk_im_cloud_conversation_members_state
        CHECK (state IN ('joined', 'invited', 'left', 'removed', 'banned'))
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_conversation_members_user
    ON im_cloud_conversation_members
        (tenant_id, organization_id, application_id, environment, user_id, state, conversation_id);

CREATE TABLE IF NOT EXISTS im_cloud_conversation_preferences (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    pinned               BOOLEAN NOT NULL DEFAULT FALSE,
    muted                BOOLEAN NOT NULL DEFAULT FALSE,
    hidden               BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_conversation_preferences
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, conversation_id, user_id
        )
);

-- ---------------------------------------------------------------------------
-- 7. Messages, per-conversation sequence, and read cursors
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_conversation_counters (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    last_seq             BIGINT NOT NULL DEFAULT 0,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_conversation_counters
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, conversation_id),
    CONSTRAINT chk_im_cloud_conversation_counters_seq CHECK (last_seq >= 0)
);

CREATE TABLE IF NOT EXISTS im_cloud_messages (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    message_seq          BIGINT NOT NULL,
    message_id           TEXT NOT NULL,
    sender_kind          TEXT NOT NULL DEFAULT 'user',
    sender_user_id       TEXT NOT NULL DEFAULT '',
    client_msg_id        TEXT,
    message_type         TEXT NOT NULL,
    payload_json         JSONB NOT NULL DEFAULT '{}'::JSONB,
    reply_to_message_id  TEXT,
    status               TEXT NOT NULL DEFAULT 'accepted',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    edited_at            TIMESTAMPTZ,
    recalled_at          TIMESTAMPTZ,
    recalled_by          TEXT,
    retention_until      TIMESTAMPTZ,
    CONSTRAINT pk_im_cloud_messages
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, conversation_id, message_seq
        ),
    CONSTRAINT uk_im_cloud_messages_id
        UNIQUE (tenant_id, organization_id, application_id, environment, message_id),
    CONSTRAINT uk_im_cloud_messages_client
        UNIQUE (
            tenant_id, organization_id, application_id, environment, conversation_id,
            sender_kind, sender_user_id, client_msg_id
        ),
    CONSTRAINT chk_im_cloud_messages_seq CHECK (message_seq > 0),
    CONSTRAINT chk_im_cloud_messages_sender_kind
        CHECK (sender_kind IN ('user', 'system')),
    CONSTRAINT chk_im_cloud_messages_status
        CHECK (status IN ('accepted', 'edited', 'recalled', 'deleted'))
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_messages_conversation
    ON im_cloud_messages
        (tenant_id, organization_id, application_id, environment, conversation_id,
         message_seq DESC);

CREATE TABLE IF NOT EXISTS im_cloud_read_cursors (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    read_seq             BIGINT NOT NULL DEFAULT 0,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_read_cursors
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, conversation_id, user_id
        ),
    CONSTRAINT chk_im_cloud_read_cursors_seq CHECK (read_seq >= 0)
);

-- ---------------------------------------------------------------------------
-- 8. Per-user client sync events
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_user_event_counters (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    last_seq             BIGINT NOT NULL DEFAULT 0,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_user_event_counters
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, user_id),
    CONSTRAINT chk_im_cloud_user_event_counters_seq CHECK (last_seq >= 0)
);

CREATE TABLE IF NOT EXISTS im_cloud_user_events (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    event_seq            BIGINT NOT NULL,
    event_type           TEXT NOT NULL,
    conversation_id      TEXT,
    message_id           TEXT,
    payload_json         JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_user_events
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, user_id, event_seq
        )
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_user_events_conversation
    ON im_cloud_user_events
        (tenant_id, organization_id, application_id, environment, user_id, conversation_id, event_seq);

-- ---------------------------------------------------------------------------
-- 9. Usage metering (application/environment granularity)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_usage_records (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    usage_id             TEXT NOT NULL,
    metric               TEXT NOT NULL,
    quantity             BIGINT NOT NULL DEFAULT 1,
    period               TEXT NOT NULL,
    occurred_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    CONSTRAINT pk_im_cloud_usage_records
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, usage_id
        ),
    CONSTRAINT chk_im_cloud_usage_records_quantity CHECK (quantity > 0)
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_usage_records_metric
    ON im_cloud_usage_records
        (tenant_id, organization_id, application_id, environment, metric, period);

-- ---------------------------------------------------------------------------
-- 10. Audit records
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS im_cloud_audit_records (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    audit_id             TEXT NOT NULL,
    action               TEXT NOT NULL,
    actor_kind           TEXT NOT NULL DEFAULT '',
    actor_id             TEXT NOT NULL DEFAULT '',
    target_type          TEXT NOT NULL DEFAULT '',
    target_id            TEXT NOT NULL DEFAULT '',
    metadata_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_audit_records
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, audit_id
        )
);

CREATE INDEX IF NOT EXISTS idx_im_cloud_audit_records_created
    ON im_cloud_audit_records
        (tenant_id, organization_id, application_id, environment, created_at DESC, audit_id);

COMMIT;
