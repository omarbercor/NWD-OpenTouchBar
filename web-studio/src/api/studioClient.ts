import type {
  ActionCatalogResponse,
  AudioOutputDevice,
  ConnectedDevice,
  GlobalDefaults,
  InstalledApp,
  ProcessEntry,
  Profile,
  TabletCommandResult,
  TelemetrySnapshot,
  TelemetryThresholds,
} from '../types/studio';

export interface ApplyThemeOptions {
  apply_accent: boolean;
  apply_corner_shape: boolean;
  apply_background_mode: boolean;
}

export function readInitialToken(): string {
  const meta =
    document.querySelector('meta[name="opentouchbar-token"]') ??
    document.querySelector('meta[name="phoenixdeck-token"]');
  const content = meta?.getAttribute('content')?.trim() ?? '';
  if (content) {
    localStorage.setItem('opentouchbar_token', content);
    return content;
  }
  return localStorage.getItem('opentouchbar_token') ?? localStorage.getItem('phoenixdeck_token') ?? '';
}

export function createApiFetch(token: string) {
  return async <T,>(path: string, init?: RequestInit): Promise<T> => {
    const headers = new Headers(init?.headers);
    if (token) {
      headers.set('Authorization', `Bearer ${token}`);
    }
    if (init?.body && typeof init.body === 'string' && !headers.has('Content-Type')) {
      headers.set('Content-Type', 'application/json');
    }
    const res = await fetch(path, { ...init, headers });
    if (!res.ok) {
      const msg = await res.text();
      throw new Error(msg || `HTTP ${res.status}`);
    }
    if (res.status === 204) {
      return undefined as T;
    }
    return (await res.json()) as T;
  };
}

export function createStudioClient(token: string) {
  const apiFetch = createApiFetch(token);

  return {
    fetchInitialBundle: () =>
      Promise.all([
        apiFetch<Profile[]>('/api/v1/profiles'),
        apiFetch<ActionCatalogResponse>('/api/v1/actions/catalog'),
        apiFetch<ConnectedDevice[]>('/api/v1/devices'),
        apiFetch<ProcessEntry[]>('/api/v1/processes'),
        apiFetch<AudioOutputDevice[]>('/api/v1/audio/outputs'),
        apiFetch<string[]>('/api/v1/assets'),
        apiFetch<TelemetrySnapshot>('/api/v1/telemetry'),
        apiFetch<TelemetryThresholds>('/api/v1/settings/telemetry'),
        apiFetch<GlobalDefaults>('/api/v1/settings/global'),
      ]),

    fetchTelemetryPoll: () =>
      Promise.all([
        apiFetch<TelemetrySnapshot>('/api/v1/telemetry'),
        apiFetch<ConnectedDevice[]>('/api/v1/devices'),
      ]),

    saveProfile: (profile: Profile) =>
      apiFetch<Profile>(`/api/v1/profiles/${encodeURIComponent(profile.id)}`, {
        method: 'PUT',
        body: JSON.stringify(profile),
      }),

    createProfile: (profile: Profile) =>
      apiFetch<Profile>('/api/v1/profiles', {
        method: 'POST',
        body: JSON.stringify(profile),
      }),

    deleteProfile: (id: string) =>
      apiFetch<void>(`/api/v1/profiles/${encodeURIComponent(id)}`, { method: 'DELETE' }),

    uploadNamedAsset: async (filename: string, data: Blob | ArrayBuffer) => {
      const safeName = filename.replace(/[^a-zA-Z0-9._-]/g, '_');
      const buf = data instanceof Blob ? await data.arrayBuffer() : data;
      return apiFetch<{ filename: string }>(`/api/v1/assets/${encodeURIComponent(safeName)}`, {
        method: 'POST',
        body: buf,
        headers: { 'Content-Type': 'application/octet-stream' },
      });
    },

    saveTelemetryThresholds: (next: TelemetryThresholds) =>
      apiFetch<TelemetryThresholds>('/api/v1/settings/telemetry', {
        method: 'PUT',
        body: JSON.stringify(next),
      }),

    saveGlobalDefaults: (next: GlobalDefaults) =>
      apiFetch<GlobalDefaults>('/api/v1/settings/global', {
        method: 'PUT',
        body: JSON.stringify(next),
      }),

    applyGlobalThemeToAll: (opts: ApplyThemeOptions) =>
      apiFetch<Profile[]>('/api/v1/settings/global/apply-theme', {
        method: 'POST',
        body: JSON.stringify(opts),
      }),

    fetchProcesses: () => apiFetch<ProcessEntry[]>('/api/v1/processes'),
    fetchInstalledApps: () => apiFetch<InstalledApp[]>('/api/v1/apps/installed'),
    pickExecutable: () =>
      apiFetch<{ cancelled: boolean; app?: InstalledApp }>('/api/v1/system/pick-file', {
        method: 'POST',
      }),
    pickFolder: () =>
      apiFetch<{ cancelled: boolean; path?: string }>('/api/v1/system/pick-folder', {
        method: 'POST',
      }),
    fetchAudioOutputs: () => apiFetch<AudioOutputDevice[]>('/api/v1/audio/outputs'),
    connectTablet: () => apiFetch<TabletCommandResult>('/api/v1/tablet/connect', { method: 'POST' }),
    installTabletApk: () => apiFetch<TabletCommandResult>('/api/v1/tablet/install-apk', { method: 'POST' }),
    fetchAiPrompt: async () => {
      const headers = new Headers();
      if (token) headers.set('Authorization', `Bearer ${token}`);
      const res = await fetch('/api/v1/ai-prompt', { headers });
      if (!res.ok) throw new Error((await res.text()) || `HTTP ${res.status}`);
      return res.text();
    },
  };
}
