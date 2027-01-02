import type {
  CreateDataChannelRequest,
  DataChannelMode,
  DataDeliveryClass,
  DataTransportProtocol,
} from './data-module.js';

/**
 * Reserved channel metadata keys that describe a game-defined transfer
 * capability profile. Game payloads stay opaque to the transport; these keys
 * let any game declare its scenario/schema while sharing one channel policy
 * model across clients and servers.
 */
export const IM_DATA_PROFILE_METADATA_KEYS = {
  gameKey: 'sdkwork.game.key',
  scenario: 'sdkwork.data.scenario',
  schema: 'sdkwork.data.schema',
  schemaVersion: 'sdkwork.data.schemaVersion',
} as const;

export type ImDataGameScenario =
  | 'realtime-state'
  | 'reliable-event'
  | 'bulk-snapshot'
  | 'broadcast-announcement';

export interface ImDataGameProfile {
  /** Stable game identifier, for example `chess` or `moba-arena`. */
  gameKey: string;
  /** Uniform transfer scenario selected by the game. */
  scenario: ImDataGameScenario;
  /** Logical payload schema identifier, for example `game.chess.move.v1`. */
  schema: string;
  /** Positive integer schema version. Defaults to 1. */
  schemaVersion?: number;
  /** Optional channel name; defaults to `<gameKey>-<scenario>`. */
  name?: string;
  /** Channel mode; defaults to the scenario default (`group` except broadcast). */
  mode?: DataChannelMode;
  /** Required when `mode` is `direct`. */
  directPeerPrincipalId?: string;
  deliveryClass?: DataDeliveryClass;
  allowedProtocols?: DataTransportProtocol[];
  ttlMs?: string | number | bigint;
  maxMembers?: number;
  maxPayloadBytes?: string | number | bigint;
  maxRetainedMessages?: number;
  /** Additional game-owned metadata; reserved profile keys are managed here. */
  metadata?: Record<string, string>;
}

export interface ImResolvedDataGameProfile {
  readonly gameKey: string;
  readonly scenario: ImDataGameScenario;
  readonly schema: string;
  readonly schemaVersion: number;
  readonly name: string;
  readonly mode: DataChannelMode;
  readonly deliveryClass: DataDeliveryClass;
  readonly allowedProtocols: DataTransportProtocol[];
  readonly ttlMs?: string;
  readonly maxMembers?: number;
  readonly maxPayloadBytes?: string;
  readonly maxRetainedMessages?: number;
  readonly directPeerPrincipalId?: string;
  readonly metadata: Record<string, string>;
}

export interface ImGameDataEnvelope<T = unknown> {
  readonly schema: string;
  readonly schemaVersion: number;
  readonly gameKey: string;
  readonly sentAtMs: string;
  readonly payload: T;
}

const SCENARIO_DEFAULTS = {
  'realtime-state': {
    mode: 'group',
    deliveryClass: 'realtime',
    allowedProtocols: ['udp', 'tcp', 'quic', 'websocket'],
  },
  'reliable-event': {
    mode: 'group',
    deliveryClass: 'standard',
    allowedProtocols: ['tcp', 'quic', 'websocket', 'http'],
  },
  'bulk-snapshot': {
    mode: 'group',
    deliveryClass: 'bulk',
    allowedProtocols: ['tcp', 'quic', 'websocket', 'http'],
  },
  'broadcast-announcement': {
    mode: 'broadcast',
    deliveryClass: 'standard',
    allowedProtocols: ['tcp', 'websocket'],
  },
} as const satisfies Record<
  ImDataGameScenario,
  {
    mode: DataChannelMode;
    deliveryClass: DataDeliveryClass;
    allowedProtocols: DataTransportProtocol[];
  }
>;

const PROFILE_TOKEN_RE = /^[a-z0-9][a-z0-9._-]*$/u;
const MAX_GAME_KEY_BYTES = 64;
const MAX_SCHEMA_BYTES = 128;

function stringifyInt64(value: string | number | bigint, field: string): string {
  if (typeof value === 'bigint') {
    if (value < 0n) {
      throw new Error(`${field} must be a non-negative int64 value.`);
    }
    return value.toString();
  }
  if (typeof value === 'number') {
    if (!Number.isSafeInteger(value) || value < 0) {
      throw new Error(`${field} must be a non-negative safe integer or decimal string.`);
    }
    return String(value);
  }
  if (!/^[0-9]+$/u.test(value)) {
    throw new Error(`${field} must be a non-negative decimal int64 string.`);
  }
  return value;
}

function validateToken(field: string, value: string, maxBytes: number): string {
  const normalized = value.trim();
  if (normalized.length === 0 || normalized.length > maxBytes || !PROFILE_TOKEN_RE.test(normalized)) {
    throw new Error(
      `${field} must match [a-z0-9][a-z0-9._-]* and contain 1 to ${maxBytes} bytes.`,
    );
  }
  return normalized;
}

/**
 * Resolves a game-defined profile into the uniform channel policy that the
 * server already enforces for all data channels. Game code supplies only its
 * scenario, schema, and optional overrides; transport behavior stays generic.
 */
export function resolveImDataGameProfile(profile: ImDataGameProfile): ImResolvedDataGameProfile {
  if (!profile || typeof profile !== 'object') {
    throw new TypeError('game data transfer profile is required.');
  }
  const gameKey = validateToken('gameKey', profile.gameKey, MAX_GAME_KEY_BYTES);
  const schema = validateToken('schema', profile.schema, MAX_SCHEMA_BYTES);
  const defaults = SCENARIO_DEFAULTS[profile.scenario];
  if (!defaults) {
    throw new Error(`unsupported data transfer scenario: ${String(profile.scenario)}`);
  }
  const schemaVersion = profile.schemaVersion ?? 1;
  if (!Number.isInteger(schemaVersion) || schemaVersion <= 0) {
    throw new Error('schemaVersion must be a positive integer.');
  }
  const mode = profile.mode ?? defaults.mode;
  if (profile.scenario === 'broadcast-announcement' && mode !== 'broadcast') {
    throw new Error('scenario broadcast-announcement requires mode "broadcast".');
  }
  if (mode === 'direct' && (!profile.directPeerPrincipalId || !profile.directPeerPrincipalId.trim())) {
    throw new Error('directPeerPrincipalId is required for direct game channels.');
  }
  if (profile.scenario === 'realtime-state' && profile.deliveryClass && profile.deliveryClass !== 'realtime') {
    throw new Error('scenario realtime-state requires deliveryClass "realtime".');
  }
  if (profile.scenario === 'reliable-event' && profile.deliveryClass && profile.deliveryClass !== 'standard') {
    throw new Error('scenario reliable-event requires deliveryClass "standard".');
  }
  if (profile.scenario === 'bulk-snapshot' && profile.deliveryClass && profile.deliveryClass !== 'bulk') {
    throw new Error('scenario bulk-snapshot requires deliveryClass "bulk".');
  }
  if (
    profile.scenario === 'broadcast-announcement'
    && profile.deliveryClass
    && profile.deliveryClass !== 'standard'
  ) {
    throw new Error('scenario broadcast-announcement requires deliveryClass "standard".');
  }
  for (const reservedKey of Object.values(IM_DATA_PROFILE_METADATA_KEYS)) {
    if (profile.metadata && Object.hasOwn(profile.metadata, reservedKey)) {
      throw new Error(`metadata key ${reservedKey} is managed by the game data profile helper.`);
    }
  }
  const allowedProtocols = [...(profile.allowedProtocols ?? defaults.allowedProtocols)];
  if (allowedProtocols.length === 0) {
    throw new Error('allowedProtocols must not be empty.');
  }
  const deliveryClass = profile.deliveryClass ?? defaults.deliveryClass;
  const metadata: Record<string, string> = {
    ...(profile.metadata ?? {}),
    [IM_DATA_PROFILE_METADATA_KEYS.gameKey]: gameKey,
    [IM_DATA_PROFILE_METADATA_KEYS.scenario]: profile.scenario,
    [IM_DATA_PROFILE_METADATA_KEYS.schema]: schema,
    [IM_DATA_PROFILE_METADATA_KEYS.schemaVersion]: String(schemaVersion),
  };
  return {
    gameKey,
    scenario: profile.scenario,
    schema,
    schemaVersion,
    name: profile.name?.trim() || `${gameKey}-${profile.scenario}`,
    mode,
    deliveryClass,
    allowedProtocols,
    ...(profile.ttlMs !== undefined ? { ttlMs: stringifyInt64(profile.ttlMs, 'ttlMs') } : {}),
    ...(profile.maxMembers !== undefined ? { maxMembers: profile.maxMembers } : {}),
    ...(profile.maxPayloadBytes !== undefined
      ? { maxPayloadBytes: stringifyInt64(profile.maxPayloadBytes, 'maxPayloadBytes') }
      : {}),
    ...(profile.maxRetainedMessages !== undefined
      ? { maxRetainedMessages: profile.maxRetainedMessages }
      : {}),
    ...(mode === 'direct' && profile.directPeerPrincipalId
      ? { directPeerPrincipalId: profile.directPeerPrincipalId.trim() }
      : {}),
    metadata,
  };
}

/** Converts a game profile into the generic server channel create request. */
export function createImGameDataChannelBody(profile: ImDataGameProfile): CreateDataChannelRequest {
  const resolved = resolveImDataGameProfile(profile);
  return {
    name: resolved.name,
    mode: resolved.mode,
    deliveryClass: resolved.deliveryClass,
    allowedProtocols: resolved.allowedProtocols,
    ...(resolved.directPeerPrincipalId !== undefined
      ? { directPeerPrincipalId: resolved.directPeerPrincipalId }
      : {}),
    ...(resolved.maxMembers !== undefined ? { maxMembers: resolved.maxMembers } : {}),
    ...(resolved.maxPayloadBytes !== undefined ? { maxPayloadBytes: resolved.maxPayloadBytes } : {}),
    ...(resolved.ttlMs !== undefined ? { ttlMs: resolved.ttlMs } : {}),
    ...(resolved.maxRetainedMessages !== undefined
      ? { maxRetainedMessages: resolved.maxRetainedMessages }
      : {}),
    metadata: resolved.metadata,
  };
}

/** Builds the uniform JSON envelope used for game payloads across languages. */
export function createImGameDataEnvelope<T = unknown>(
  profile: ImDataGameProfile,
  payload: T,
  options: { sentAtMs?: string | number | bigint } = {},
): ImGameDataEnvelope<T> {
  const resolved = resolveImDataGameProfile(profile);
  const sentAtMs = options.sentAtMs === undefined
    ? String(Date.now())
    : stringifyInt64(options.sentAtMs, 'sentAtMs');
  return {
    schema: resolved.schema,
    schemaVersion: resolved.schemaVersion,
    gameKey: resolved.gameKey,
    sentAtMs,
    payload,
  };
}

/**
 * Validates and extracts the uniform game data envelope from a decoded JSON
 * value, JSON string, or UTF-8 byte array received over any transport.
 */
export function parseImGameDataEnvelope<T = unknown>(
  value: unknown,
): ImGameDataEnvelope<T> {
  let parsed: unknown = value;
  if (typeof value === 'string') {
    parsed = JSON.parse(value);
  } else if (value instanceof Uint8Array) {
    parsed = JSON.parse(new TextDecoder().decode(value));
  }
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('game data envelope must be a JSON object.');
  }
  const record = parsed as Record<string, unknown>;
  const gameKey = validateToken('gameKey', String(record.gameKey ?? ''), MAX_GAME_KEY_BYTES);
  const schema = validateToken('schema', String(record.schema ?? ''), MAX_SCHEMA_BYTES);
  const schemaVersion = record.schemaVersion;
  if (typeof schemaVersion !== 'number' || !Number.isInteger(schemaVersion) || schemaVersion <= 0) {
    throw new Error('schemaVersion must be a positive integer.');
  }
  const sentAtMs = stringifyInt64(
    typeof record.sentAtMs === 'string' || typeof record.sentAtMs === 'number'
      || typeof record.sentAtMs === 'bigint'
      ? record.sentAtMs
      : '',
    'sentAtMs',
  );
  if (!Object.hasOwn(record, 'payload')) {
    throw new Error('game data envelope requires payload.');
  }
  return {
    schema,
    schemaVersion,
    gameKey,
    sentAtMs,
    payload: record.payload as T,
  };
}
