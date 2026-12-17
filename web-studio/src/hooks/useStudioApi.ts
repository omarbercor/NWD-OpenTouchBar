import { useCallback, useEffect, useMemo, useState } from 'react';
import { type ApplyThemeOptions, createStudioClient, readInitialToken } from '../api/studioClient';
import type {
  ActionCatalogResponse, AudioOutputDevice, ConnectedDevice, GlobalDefaults,
  InstalledApp, ProcessEntry, Profile, TelemetrySnapshot, TelemetryThresholds,
} from '../types/studio';

export function useStudioApi() {
  const [token, setToken] = useState<string>(readInitialToken);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [catalog, setCatalog] = useState<ActionCatalogResponse | null>(null);
  const [devices, setDevices] = useState<ConnectedDevice[]>([]);
  const [processes, setProcesses] = useState<ProcessEntry[]>([]);
  const [installedApps, setInstalledApps] = useState<InstalledApp[]>([]);
  const [audioOutputs, setAudioOutputs] = useState<AudioOutputDevice[]>([]);
  const [assets, setAssets] = useState<string[]>([]);
  const [telemetry, setTelemetry] = useState<TelemetrySnapshot>({ metrics: {}, levels: {} });
  const [thresholds, setThresholds] = useState<TelemetryThresholds | null>(null);
  const [globalDefaults, setGlobalDefaults] = useState<GlobalDefaults | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const client = useMemo(() => createStudioClient(token), [token]);

  const loadAll = useCallback(async () => {
    if (!token) { setLoading(false); return; }
    setLoading(true);
    setError(null);
    try {
      const [profList, cat, devList, procList, audioList, assetList, telSnap, telCfg, globalCfg] =
        await client.fetchInitialBundle();
      setProfiles(profList);
      setCatalog(cat);
      setDevices(devList);
      setProcesses(procList);
      setAudioOutputs(audioList);
      setAssets(assetList);
      setTelemetry(telSnap);
      setThresholds(telCfg);
      setGlobalDefaults(globalCfg);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed loading NWD: OpenTouchBar daemon data');
    } finally {
      setLoading(false);
    }
  }, [client, token]);

  useEffect(() => { void loadAll(); }, [loadAll]);

  useEffect(() => {
    if (!token) return;
    const id = window.setInterval(async () => {
      try {
        const [telSnap, devList] = await client.fetchTelemetryPoll();
        setTelemetry(telSnap);
        setDevices(devList);
      } catch { /* Silent background poll; explicit actions surface errors. */ }
    }, 2000);
    return () => window.clearInterval(id);
  }, [client, token]);

  const updateToken = (next: string) => {
    const trimmed = next.trim();
    localStorage.setItem('opentouchbar_token', trimmed);
    setToken(trimmed);
  };

  const saveProfile = async (profile: Profile) => {
    const saved = await client.saveProfile(profile);
    setProfiles((prev) => prev.map((p) => (p.id === saved.id ? saved : p)));
    return saved;
  };

  const createProfile = async (profile: Profile) => {
    const created = await client.createProfile(profile);
    setProfiles((prev) => [...prev, created]);
    return created;
  };

  const deleteProfile = async (id: string) => {
    await client.deleteProfile(id);
    setProfiles((prev) => prev.filter((p) => p.id !== id));
  };

  const uploadNamedAsset = async (filename: string, data: Blob | ArrayBuffer) => {
    const res = await client.uploadNamedAsset(filename, data);
    setAssets((prev) => (prev.includes(res.filename) ? prev : [...prev, res.filename].sort()));
    return res.filename;
  };

  const saveTelemetryThresholds = async (next: TelemetryThresholds) => {
    const saved = await client.saveTelemetryThresholds(next);
    setThresholds(saved);
    return saved;
  };

  const saveGlobalDefaults = async (next: GlobalDefaults) => {
    const saved = await client.saveGlobalDefaults(next);
    setGlobalDefaults(saved);
    return saved;
  };

  const applyGlobalThemeToAll = async (opts: ApplyThemeOptions) => {
    const updated = await client.applyGlobalThemeToAll(opts);
    setProfiles(updated);
    return updated;
  };

  const refreshProcesses = async () => {
    const procList = await client.fetchProcesses();
    setProcesses(procList);
    return procList;
  };

  const refreshInstalledApps = async () => {
    const list = await client.fetchInstalledApps();
    setInstalledApps(list);
    return list;
  };

  const refreshAudioOutputs = async () => {
    const audioList = await client.fetchAudioOutputs();
    setAudioOutputs(audioList);
    return audioList;
  };

  return {
    token, updateToken, profiles, catalog, devices, processes, installedApps, audioOutputs,
    assets, telemetry, thresholds, globalDefaults, loading, error, reload: loadAll,
    saveProfile, createProfile, deleteProfile,
    uploadAsset: (file: File) => uploadNamedAsset(file.name, file),
    uploadNamedAsset, saveTelemetryThresholds, saveGlobalDefaults, applyGlobalThemeToAll,
    refreshProcesses, refreshInstalledApps, refreshAudioOutputs,
    fetchAiPrompt: client.fetchAiPrompt,
    connectTablet: client.connectTablet,
    installTabletApk: client.installTabletApk,
    pickExecutable: client.pickExecutable, pickFolder: client.pickFolder,
  };
}
