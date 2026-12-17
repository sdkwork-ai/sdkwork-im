import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { CloudApplication, CloudCreateApplicationRequest, CloudCreateCredentialRequest, CloudCreateUserRequest, CloudCredential, CloudCredentialSecret, CloudEnvironment, CloudUpdateApplicationRequest, CloudUpdateUserRequest, CloudUsageSummary, CloudUser, PageInfo } from '../types';


export interface CloudCloudBackendUsageRetrieveParams {
  period?: string;
}

export class CloudCloudBackendUsageApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve environment usage for a calendar month */
  async retrieve(applicationId: string, environment: string, params?: CloudCloudBackendUsageRetrieveParams, requestOptions?: ApiRequestOptions): Promise<CloudUsageSummary> {
    const query = buildQueryString([
      { name: 'period', value: params?.period, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<CloudUsageSummary>(appendQueryString(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/usage`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface CloudCloudBackendUsersListParams {
  pageSize?: number;
  cursor?: string;
  status?: string;
}

export class CloudCloudBackendUsersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List environment application users */
  async list(applicationId: string, environment: string, params?: CloudCloudBackendUsersListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudUser[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudUser[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/users`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create an environment application user */
  async create(applicationId: string, environment: string, body: CloudCreateUserRequest, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/users`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve an environment application user */
  async retrieve(applicationId: string, environment: string, userId: string, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/users/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update an environment application user */
  async update(applicationId: string, environment: string, userId: string, body: CloudUpdateUserRequest, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/users/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudBackendCredentialsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List environment credentials (masked) */
  async list(applicationId: string, environment: string, requestOptions?: ApiRequestOptions): Promise<{ items: CloudCredential[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: CloudCredential[]; pageInfo: PageInfo; }>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create a client credential or server key */
  async create(applicationId: string, environment: string, body: CloudCreateCredentialRequest, requestOptions?: ApiRequestOptions): Promise<CloudCredentialSecret> {
    return this.client.request<CloudCredentialSecret>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Revoke an environment credential */
  async revoke(applicationId: string, environment: string, credentialId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials/${serializePathParameter(credentialId, { name: 'credentialId', style: 'simple', explode: false })}/revoke`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }

/** Rotate an environment credential */
  async rotate(applicationId: string, environment: string, credentialId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials/${serializePathParameter(credentialId, { name: 'credentialId', style: 'simple', explode: false })}/rotate`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }
}

export class CloudCloudBackendEnvironmentsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List application environments */
  async list(applicationId: string, requestOptions?: ApiRequestOptions): Promise<{ items: CloudEnvironment[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: CloudEnvironment[]; pageInfo: PageInfo; }>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface CloudCloudBackendApplicationsListParams {
  pageSize?: number;
  cursor?: string;
}

export class CloudCloudBackendApplicationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List tenant applications */
  async list(params?: CloudCloudBackendApplicationsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudApplication[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudApplication[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/admin/cloud/applications`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create an IM application */
  async create(body: CloudCreateApplicationRequest, requestOptions?: ApiRequestOptions): Promise<CloudApplication> {
    return this.client.request<CloudApplication>(backendApiPath(`/admin/cloud/applications`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve an IM application */
  async retrieve(applicationId: string, requestOptions?: ApiRequestOptions): Promise<CloudApplication> {
    return this.client.request<CloudApplication>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update an IM application */
  async update(applicationId: string, body: CloudUpdateApplicationRequest, requestOptions?: ApiRequestOptions): Promise<CloudApplication> {
    return this.client.request<CloudApplication>(backendApiPath(`/admin/cloud/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudBackendApi {
  public readonly applications: CloudCloudBackendApplicationsApi;
  public readonly environments: CloudCloudBackendEnvironmentsApi;
  public readonly credentials: CloudCloudBackendCredentialsApi;
  public readonly users: CloudCloudBackendUsersApi;
  public readonly usage: CloudCloudBackendUsageApi;

  constructor(client: HttpClient) {
    this.applications = new CloudCloudBackendApplicationsApi(client);
    this.environments = new CloudCloudBackendEnvironmentsApi(client);
    this.credentials = new CloudCloudBackendCredentialsApi(client);
    this.users = new CloudCloudBackendUsersApi(client);
    this.usage = new CloudCloudBackendUsageApi(client);
  }

}

export class CloudApi {
  public readonly cloudBackend: CloudCloudBackendApi;

  constructor(client: HttpClient) {
    this.cloudBackend = new CloudCloudBackendApi(client);
  }

}

export function createCloudApi(client: HttpClient): CloudApi {
  return new CloudApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
