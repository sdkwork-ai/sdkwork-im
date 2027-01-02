import React, { useCallback, useEffect, useState } from 'react';
import { KeyRound, Layers, Plus, RefreshCw, Rocket, RotateCw, Trash2, Users } from 'lucide-react';
import { getImBackendSdkClientWithSession } from '@sdkwork/im-pc-core';

type CloudClient = ReturnType<typeof getImBackendSdkClientWithSession>['cloud']['cloudBackend'];
type ApplicationPage = Awaited<ReturnType<CloudClient['applications']['list']>>;
type CloudApplication = ApplicationPage['items'][number];
type CloudEnvironment = Awaited<ReturnType<CloudClient['environments']['list']>>['items'][number];
type CloudCredential = Awaited<ReturnType<CloudClient['credentials']['list']>>['items'][number];
type CloudUser = Awaited<ReturnType<CloudClient['users']['list']>>['items'][number];
type CloudUsage = Awaited<ReturnType<CloudClient['usage']['retrieve']>>;

function client(): CloudClient {
  return getImBackendSdkClientWithSession().cloud.cloudBackend;
}

function describeError(cause: unknown): string {
  if (cause instanceof Error && cause.message.trim()) return cause.message;
  return 'The IM Cloud request failed.';
}

function currentPeriod(): string {
  const now = new Date();
  return `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}`;
}

/**
 * End-to-end onboarding snippet for the selected application environment.
 * The API base stays a placeholder: the console works on the admin origin,
 * while the Cloud Open API is served from the application's own origin.
 */
export function buildQuickStartSnippet(input: {
  appKey: string;
  environment: string;
  serverKeyPrefix?: string;
}): string {
  const base = 'https://<your-im-host>';
  const serverKey = input.serverKeyPrefix
    ? `${input.serverKeyPrefix}...`
    : '<server-key>';
  return [
    `# Application: ${input.appKey} · environment: ${input.environment}`,
    '# 1. Install the generated SDK (server and client packages share this facade)',
    'npm install @sdkwork/im-sdk',
    '',
    '# 2. Server SDK (Node/TypeScript backend; keep the imsk_ server key server-side)',
    "const { createCloudServerClient } = await import('@sdkwork/im-sdk');",
    `const server = createCloudServerClient({ baseUrl: '${base}', serverKey: '${serverKey}' });`,
    "await server.createUser({ userId: 'user-10001', nickname: 'Alice' });",
    "const session = await server.issueUserToken('user-10001', { deviceId: 'web-1', deviceName: 'Chrome', deviceType: 'web' });",
    '',
    '# 3. Client SDK (browser/mobile/desktop app; use the short-lived imut. user token)',
    "const { createCloudAppUserClient } = await import('@sdkwork/im-sdk');",
    `const client = createCloudAppUserClient({ baseUrl: '${base}', appUserToken: session.token });`,
    'const inbox = await client.listConversations({ pageSize: 20 });',
    'const sync = await client.sync({ since: \'0\', pageSize: 100 });',
    "await client.sendMessage(inbox.items[0].conversationId, { messageType: 'text', payload: { text: 'Hello' }, clientMsgId: 'c-1' });",
    '',
    '# 4. Raw HTTP equivalents (debugging only)',
    '# Provision an application user:',
    `curl -X POST ${base}/im/v3/api/cloud/users \\`,
    `  -H "X-API-Key: ${serverKey}" -H "Content-Type: application/json" \\`,
    '  -d \'{"userId":"user-10001","nickname":"Alice"}\'',
    '',
    '# Issue a client session token for that user:',
    `curl -X POST ${base}/im/v3/api/cloud/users/user-10001/tokens \\`,
    `  -H "X-API-Key: ${serverKey}" -H "Content-Type: application/json" -d '{}'`,
    '',
    '# Create a group conversation and send a server-side message:',
    `curl -X POST ${base}/im/v3/api/cloud/conversations/groups \\`,
    `  -H "X-API-Key: ${serverKey}" -H "Content-Type: application/json" \\`,
    '  -d \'{"name":"Support","memberUserIds":["user-10001"],"ownerUserId":"user-10001"}\'',
    '',
    `curl -X POST ${base}/im/v3/api/cloud/conversations/<conversationId>/messages \\`,
    `  -H "X-API-Key: ${serverKey}" -H "Content-Type: application/json" \\`,
    '  -d \'{"messageType":"text","payload":{"text":"Hello"},"clientMsgId":"welcome-1"}\'',
    '',
    '# Client requests carry the same imut. user token in both Authorization and Access-Token headers:',
    `curl ${base}/im/v3/api/cloud/client/sync \\`,
    '  -H "Authorization: Bearer <user-token>" -H "Access-Token: <user-token>"',
    `curl -X POST ${base}/im/v3/api/cloud/client/conversations/<conversationId>/messages \\`,
    '  -H "Authorization: Bearer <user-token>" -H "Access-Token: <user-token>" \\',
    '  -H "Content-Type: application/json" \\',
    '  -d \'{"messageType":"text","payload":{"text":"Hi"},"clientMsgId":"c-1"}\'',
  ].join('\n');
}

function StatusBadge({ status }: { status: string }) {
  const active = status === 'active';
  return (
    <span
      className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium ${
        active
          ? 'bg-emerald-500/15 text-emerald-400'
          : 'bg-amber-500/15 text-amber-400'
      }`}
    >
      {status}
    </span>
  );
}

export const ConsoleCloud: React.FC = () => {
  const [applications, setApplications] = useState<CloudApplication[]>([]);
  const [selectedAppId, setSelectedAppId] = useState('');
  const [environments, setEnvironments] = useState<CloudEnvironment[]>([]);
  const [environment, setEnvironment] = useState('development');
  const [credentials, setCredentials] = useState<CloudCredential[]>([]);
  const [users, setUsers] = useState<CloudUser[]>([]);
  const [usage, setUsage] = useState<CloudUsage | null>(null);
  const [secret, setSecret] = useState<{ label: string; value: string } | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [newAppKey, setNewAppKey] = useState('');
  const [newAppName, setNewAppName] = useState('');
  const [credentialKind, setCredentialKind] = useState<'server' | 'client'>('server');
  const [credentialName, setCredentialName] = useState('');
  const [newUserId, setNewUserId] = useState('');
  const [newUserNickname, setNewUserNickname] = useState('');
  const [quickStartCopied, setQuickStartCopied] = useState(false);

  const loadApplications = useCallback(async (preferredId?: string) => {
    setLoading(true);
    setError(null);
    try {
      const page = await client().applications.list({ pageSize: 100 });
      setApplications(page.items);
      setSelectedAppId((previous) => {
        if (preferredId && page.items.some((item) => item.applicationId === preferredId)) {
          return preferredId;
        }
        if (previous && page.items.some((item) => item.applicationId === previous)) {
          return previous;
        }
        return page.items[0]?.applicationId ?? '';
      });
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadApplications();
  }, [loadApplications]);

  useEffect(() => {
    if (!selectedAppId) {
      setEnvironments([]);
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const page = await client().environments.list(selectedAppId);
        if (cancelled) return;
        setEnvironments(page.items);
        setEnvironment((previous) => {
          if (page.items.some((item) => item.environment === previous)) return previous;
          return page.items[0]?.environment ?? 'development';
        });
      } catch (cause) {
        if (!cancelled) setError(describeError(cause));
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [selectedAppId]);

  const loadEnvironmentData = useCallback(async () => {
    if (!selectedAppId || !environment) return;
    setLoading(true);
    setError(null);
    try {
      const [credentialPage, userPage, usageSummary] = await Promise.all([
        client().credentials.list(selectedAppId, environment),
        client().users.list(selectedAppId, environment, { pageSize: 100 }),
        client().usage.retrieve(selectedAppId, environment, { period: currentPeriod() }),
      ]);
      setCredentials(credentialPage.items);
      setUsers(userPage.items);
      setUsage(usageSummary);
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setLoading(false);
    }
  }, [selectedAppId, environment]);

  useEffect(() => {
    void loadEnvironmentData();
  }, [loadEnvironmentData]);

  const selectedApplication = applications.find((item) => item.applicationId === selectedAppId);

  const activeServerKeyPrefix = credentials.find(
    (credential) => credential.kind === 'server' && credential.status === 'active',
  )?.secretPrefix;

  const quickStartSnippet = selectedApplication
    ? buildQuickStartSnippet({
        appKey: selectedApplication.appKey,
        environment,
        serverKeyPrefix: activeServerKeyPrefix,
      })
    : '';

  const copyQuickStart = async () => {
    try {
      await navigator.clipboard.writeText(quickStartSnippet);
      setQuickStartCopied(true);
    } catch {
      setQuickStartCopied(false);
    }
  };

  const createApplication = async (event: React.FormEvent) => {
    event.preventDefault();
    setError(null);
    try {
      const created = await client().applications.create({
        appKey: newAppKey.trim(),
        name: newAppName.trim(),
      });
      setNewAppKey('');
      setNewAppName('');
      await loadApplications(created.applicationId);
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const toggleApplicationStatus = async () => {
    if (!selectedApplication) return;
    setError(null);
    try {
      await client().applications.update(selectedApplication.applicationId, {
        status: selectedApplication.status === 'active' ? 'disabled' : 'active',
      });
      await loadApplications(selectedApplication.applicationId);
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const createCredential = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!selectedAppId) return;
    setError(null);
    try {
      const body = {
        kind: credentialKind,
        ...(credentialName.trim() ? { name: credentialName.trim() } : {}),
      };
      const created = await client().credentials.create(selectedAppId, environment, body);
      setSecret({
        label: `${credentialKind === 'server' ? 'Server key' : 'Client credential'} created — copy it now, it will not be shown again`,
        value: created.secret,
      });
      setCredentialName('');
      await loadEnvironmentData();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const rotateCredential = async (credential: CloudCredential) => {
    if (!selectedAppId) return;
    setError(null);
    try {
      const rotated = await client().credentials.rotate(
        selectedAppId,
        environment,
        credential.credentialId,
      );
      setSecret({
        label: 'Credential rotated — the old secret is revoked; copy the new secret now',
        value: rotated.secret,
      });
      await loadEnvironmentData();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const revokeCredential = async (credential: CloudCredential) => {
    if (!selectedAppId) return;
    setError(null);
    try {
      await client().credentials.revoke(selectedAppId, environment, credential.credentialId);
      await loadEnvironmentData();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const createUser = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!selectedAppId) return;
    setError(null);
    try {
      const body = {
        userId: newUserId.trim(),
        ...(newUserNickname.trim() ? { nickname: newUserNickname.trim() } : {}),
      };
      await client().users.create(selectedAppId, environment, body);
      setNewUserId('');
      setNewUserNickname('');
      await loadEnvironmentData();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const toggleUserStatus = async (user: CloudUser) => {
    if (!selectedAppId) return;
    setError(null);
    try {
      await client().users.update(selectedAppId, environment, user.userId, {
        status: user.status === 'active' ? 'disabled' : 'active',
      });
      await loadEnvironmentData();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-console-text-main">IM Cloud</h2>
          <p className="mt-1 text-sm text-console-text-muted">
            Applications, environments, credentials, application users, and usage.
            Each application is an isolated communication tenant.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void loadApplications(selectedAppId)}
          className="inline-flex items-center gap-2 rounded-lg border border-console-border px-3 py-2 text-sm text-console-text-main hover:bg-console-bg-hover"
        >
          <RefreshCw size={15} className={loading ? 'animate-spin' : undefined} />
          Refresh
        </button>
      </header>

      {error && (
        <div role="alert" className="rounded-lg border border-red-500/40 bg-red-500/10 px-4 py-3 text-sm text-red-300">
          {error}
        </div>
      )}

      {secret && (
        <div className="rounded-xl border border-amber-500/40 bg-amber-500/10 p-4">
          <div className="flex items-start justify-between gap-3">
            <div className="min-w-0">
              <div className="text-sm font-medium text-amber-200">{secret.label}</div>
              <code className="mt-2 block break-all rounded bg-black/30 px-3 py-2 text-xs text-amber-100">
                {secret.value}
              </code>
            </div>
            <button
              type="button"
              onClick={() => setSecret(null)}
              className="shrink-0 rounded-lg border border-amber-500/40 px-3 py-1.5 text-xs text-amber-200 hover:bg-amber-500/10"
            >
              Dismiss
            </button>
          </div>
        </div>
      )}

      <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
        <div className="mb-4 flex items-center gap-2 text-sm font-semibold text-console-text-main">
          <Layers size={16} /> Applications
        </div>

        <div className="grid gap-5 lg:grid-cols-[1fr_360px]">
          <div className="space-y-2">
            {applications.length === 0 && (
              <p className="rounded-lg border border-dashed border-console-border px-3 py-6 text-center text-sm text-console-text-muted">
                No IM Cloud applications yet. Create the first application to get its
                development, test, and production environments.
              </p>
            )}
            {applications.map((application) => {
              const selected = application.applicationId === selectedAppId;
              return (
                <button
                  key={application.applicationId}
                  type="button"
                  onClick={() => setSelectedAppId(application.applicationId)}
                  className={`flex w-full items-center justify-between gap-3 rounded-lg border px-3 py-2.5 text-left transition-colors ${
                    selected
                      ? 'border-blue-500/60 bg-blue-500/10'
                      : 'border-console-border hover:bg-console-bg-hover'
                  }`}
                >
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium text-console-text-main">
                      {application.name}
                    </span>
                    <span className="block truncate text-xs text-console-text-muted">
                      {application.appKey} · {application.applicationId}
                    </span>
                  </span>
                  <StatusBadge status={application.status} />
                </button>
              );
            })}
          </div>

          <form onSubmit={createApplication} className="space-y-3 rounded-lg border border-console-border p-4">
            <div className="text-sm font-medium text-console-text-main">Create application</div>
            <label className="block text-xs text-console-text-muted">
              App key (lowercase, unique in the tenant)
              <input
                value={newAppKey}
                onChange={(event) => setNewAppKey(event.target.value)}
                required
                minLength={3}
                maxLength={64}
                placeholder="my-chat-app"
                className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
              />
            </label>
            <label className="block text-xs text-console-text-muted">
              Name
              <input
                value={newAppName}
                onChange={(event) => setNewAppName(event.target.value)}
                required
                maxLength={120}
                placeholder="Customer support chat"
                className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
              />
            </label>
            <button
              type="submit"
              className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-500"
            >
              <Plus size={15} /> Create application
            </button>
          </form>
        </div>

        {selectedApplication && (
          <div className="mt-4 flex flex-wrap items-center gap-3 border-t border-console-border pt-4 text-sm">
            <span className="text-console-text-muted">Selected:</span>
            <span className="font-medium text-console-text-main">{selectedApplication.name}</span>
            <span className="text-xs text-console-text-muted">
              type {selectedApplication.appType} · created {selectedApplication.createdAt}
            </span>
            <button
              type="button"
              onClick={() => void toggleApplicationStatus()}
              className="ml-auto rounded-lg border border-console-border px-3 py-1.5 text-xs text-console-text-main hover:bg-console-bg-hover"
            >
              {selectedApplication.status === 'active' ? 'Disable application' : 'Enable application'}
            </button>
          </div>
        )}
      </section>

      {selectedApplication && (
        <>
          <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
            <div className="mb-3 flex flex-wrap items-center gap-3">
              <div className="text-sm font-semibold text-console-text-main">Environment</div>
              <div className="flex flex-wrap gap-2">
                {environments.map((item) => (
                  <button
                    key={item.environment}
                    type="button"
                    onClick={() => setEnvironment(item.environment)}
                    className={`rounded-full border px-3 py-1 text-xs ${
                      item.environment === environment
                        ? 'border-blue-500/60 bg-blue-500/10 text-blue-300'
                        : 'border-console-border text-console-text-muted hover:bg-console-bg-hover'
                    }`}
                  >
                    {item.environment}
                  </button>
                ))}
              </div>
              <span className="text-xs text-console-text-muted">
                Data, users and credentials are isolated per environment.
              </span>
            </div>
          </section>

          <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
            <div className="mb-4 flex items-center gap-2 text-sm font-semibold text-console-text-main">
              <KeyRound size={16} /> Credentials ({environment})
            </div>
            <div className="grid gap-5 lg:grid-cols-[1fr_340px]">
              <div className="overflow-x-auto">
                <table className="w-full text-left text-xs">
                  <thead className="text-console-text-muted">
                    <tr>
                      <th className="px-2 py-1.5 font-medium">Kind</th>
                      <th className="px-2 py-1.5 font-medium">Name</th>
                      <th className="px-2 py-1.5 font-medium">Prefix</th>
                      <th className="px-2 py-1.5 font-medium">Status</th>
                      <th className="px-2 py-1.5 font-medium">Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {credentials.length === 0 && (
                      <tr>
                        <td colSpan={5} className="px-2 py-5 text-center text-console-text-muted">
                          No credentials in this environment yet.
                        </td>
                      </tr>
                    )}
                    {credentials.map((credential) => (
                      <tr key={credential.credentialId} className="border-t border-console-border">
                        <td className="px-2 py-2">{credential.kind}</td>
                        <td className="px-2 py-2">{credential.name || '—'}</td>
                        <td className="px-2 py-2 font-mono">{credential.secretPrefix}</td>
                        <td className="px-2 py-2"><StatusBadge status={credential.status} /></td>
                        <td className="px-2 py-2">
                          {credential.status === 'active' && (
                            <span className="inline-flex gap-1">
                              <button
                                type="button"
                                title="Rotate credential"
                                onClick={() => void rotateCredential(credential)}
                                className="rounded border border-console-border p-1 hover:bg-console-bg-hover"
                              >
                                <RotateCw size={13} />
                              </button>
                              <button
                                type="button"
                                title="Revoke credential"
                                onClick={() => void revokeCredential(credential)}
                                className="rounded border border-console-border p-1 text-red-400 hover:bg-red-500/10"
                              >
                                <Trash2 size={13} />
                              </button>
                            </span>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              <form onSubmit={createCredential} className="space-y-3 rounded-lg border border-console-border p-4">
                <div className="text-sm font-medium text-console-text-main">Create credential</div>
                <label className="block text-xs text-console-text-muted">
                  Kind
                  <select
                    value={credentialKind}
                    onChange={(event) => setCredentialKind(event.target.value === 'client' ? 'client' : 'server')}
                    className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
                  >
                    <option value="server">Server key (server API)</option>
                    <option value="client">Client credential</option>
                  </select>
                </label>
                <label className="block text-xs text-console-text-muted">
                  Name
                  <input
                    value={credentialName}
                    onChange={(event) => setCredentialName(event.target.value)}
                    maxLength={120}
                    placeholder="production-backend"
                    className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
                  />
                </label>
                <button
                  type="submit"
                  className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-500"
                >
                  <Plus size={15} /> Create credential
                </button>
                <p className="text-[11px] leading-4 text-console-text-muted">
                  The plaintext secret is shown once. Server keys use X-API-Key. Store it in
                  your backend secret manager.
                </p>
              </form>
            </div>
          </section>

          <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2 text-sm font-semibold text-console-text-main">
                <Rocket size={16} /> Quick start ({environment})
              </div>
              <button
                type="button"
                onClick={() => void copyQuickStart()}
                className="rounded-lg border border-console-border px-3 py-1.5 text-xs text-console-text-main hover:bg-console-bg-hover"
              >
                {quickStartCopied ? 'Copied' : 'Copy commands'}
              </button>
            </div>
            <p className="mb-3 text-xs leading-5 text-console-text-muted">
              Provision an application user, issue a client session token, then send and sync
              messages through the generated IM Cloud SDK or the HTTP API below. Replace
              {' '}<code>&lt;your-im-host&gt;</code> with the application origin and keep the server
              key in your backend secret manager.
            </p>
            <pre className="max-h-80 overflow-auto rounded-lg border border-console-border bg-black/20 p-3 text-[11px] leading-5 text-console-text-main">
              <code>{quickStartSnippet}</code>
            </pre>
          </section>

          <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
            <div className="mb-4 flex items-center gap-2 text-sm font-semibold text-console-text-main">
              <Users size={16} /> Application users ({environment})
            </div>
            <div className="grid gap-5 lg:grid-cols-[1fr_340px]">
              <div className="max-h-80 overflow-auto">
                <table className="w-full text-left text-xs">
                  <thead className="text-console-text-muted">
                    <tr>
                      <th className="px-2 py-1.5 font-medium">User ID</th>
                      <th className="px-2 py-1.5 font-medium">Nickname</th>
                      <th className="px-2 py-1.5 font-medium">Status</th>
                      <th className="px-2 py-1.5 font-medium">Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {users.length === 0 && (
                      <tr>
                        <td colSpan={4} className="px-2 py-5 text-center text-console-text-muted">
                          No application users in this environment yet.
                        </td>
                      </tr>
                    )}
                    {users.map((user) => (
                      <tr key={user.userId} className="border-t border-console-border">
                        <td className="px-2 py-2 font-mono">{user.userId}</td>
                        <td className="px-2 py-2">{user.nickname || '—'}</td>
                        <td className="px-2 py-2"><StatusBadge status={user.status} /></td>
                        <td className="px-2 py-2">
                          {user.status !== 'deactivated' && (
                            <button
                              type="button"
                              onClick={() => void toggleUserStatus(user)}
                              className="rounded border border-console-border px-2 py-1 hover:bg-console-bg-hover"
                            >
                              {user.status === 'active' ? 'Disable' : 'Enable'}
                            </button>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              <form onSubmit={createUser} className="space-y-3 rounded-lg border border-console-border p-4">
                <div className="text-sm font-medium text-console-text-main">Create application user</div>
                <label className="block text-xs text-console-text-muted">
                  User ID (customer business id)
                  <input
                    value={newUserId}
                    onChange={(event) => setNewUserId(event.target.value)}
                    required
                    maxLength={128}
                    placeholder="user-10001"
                    className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
                  />
                </label>
                <label className="block text-xs text-console-text-muted">
                  Nickname
                  <input
                    value={newUserNickname}
                    onChange={(event) => setNewUserNickname(event.target.value)}
                    maxLength={128}
                    placeholder="Alice"
                    className="mt-1 w-full rounded-lg border border-console-border bg-console-input-bg px-3 py-2 text-sm text-console-text-main outline-none focus:ring-2 focus:ring-blue-500/40"
                  />
                </label>
                <button
                  type="submit"
                  className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-500"
                >
                  <Plus size={15} /> Create user
                </button>
              </form>
            </div>
          </section>

          <section className="rounded-xl border border-console-border bg-console-bg-panel p-5">
            <div className="mb-3 text-sm font-semibold text-console-text-main">
              Usage · {usage?.period ?? currentPeriod()} ({environment})
            </div>
            {usage && usage.metrics.length > 0 ? (
              <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                {usage.metrics.map((metric) => (
                  <div key={metric.metric} className="rounded-lg border border-console-border p-3">
                    <div className="text-xs text-console-text-muted">{metric.metric}</div>
                    <div className="mt-1 text-lg font-semibold text-console-text-main">
                      {metric.quantity}
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <p className="text-sm text-console-text-muted">
                No metered usage has been recorded in this period yet.
              </p>
            )}
          </section>
        </>
      )}
    </div>
  );
};
