import { useEffect, useState } from 'react';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import type {
  ActionCatalogResponse, AudioOutputDevice, ConnectedDevice, GlobalDefaults,
  TabletCommandResult, TelemetrySnapshot, TelemetryThresholds,
} from '../types/studio';
import { DevicesTokenSection } from './DevicesTokenSection';
import { GlobalSidebarEditor } from './GlobalSidebarEditor';
import { GlobalStyleDefaultsSection } from './GlobalStyleDefaultsSection';
import { TelemetryAlertsSection } from './TelemetryAlertsSection';

interface SettingsViewProps {
  telemetry: TelemetrySnapshot;
  thresholds: TelemetryThresholds | null;
  globalDefaults: GlobalDefaults | null;
  catalog: ActionCatalogResponse | null;
  audioOutputs: AudioOutputDevice[];
  devices: ConnectedDevice[];
  token: string;
  onRefreshAudioOutputs: () => void;
  onUploadNamedAsset: (filename: string, data: Blob) => Promise<string>;
  onPickFolder: () => Promise<string | null>;
  onSaveThresholds: (next: TelemetryThresholds) => Promise<TelemetryThresholds>;
  onSaveGlobalDefaults: (next: GlobalDefaults) => Promise<GlobalDefaults>;
  onApplyGlobalThemeToAll: (opts: { apply_accent: boolean; apply_corner_shape: boolean; apply_background_mode: boolean }) => Promise<unknown>;
  onConnectTablet: () => Promise<TabletCommandResult>;
  onInstallTabletApk: () => Promise<TabletCommandResult>;
}

const DEFAULT_THRESHOLDS: TelemetryThresholds = {
  cpu_percent: { warn: 75, danger: 90 }, ram_percent: { warn: 80, danger: 92 },
  gpu_temp_c: { warn: 65, danger: 80 }, gpu_percent: { warn: 85, danger: 96 },
};

const TABS = [
  ['defaults', 'settings.tab.defaults'], ['sidebar', 'settings.tab.sidebar'],
  ['telemetry', 'settings.tab.telemetry'], ['devices', 'settings.tab.devices'],
] as const;

type SettingsSection = (typeof TABS)[number][0];

export function SettingsView(props: SettingsViewProps) {
  const { t } = useI18n();
  const { telemetry, thresholds, globalDefaults, devices, token } = props;
  const [section, setSection] = useState<SettingsSection>('defaults');
  const [telDraft, setTelDraft] = useState<TelemetryThresholds>(thresholds ?? DEFAULT_THRESHOLDS);
  const [globalDraft, setGlobalDraft] = useState<GlobalDefaults | null>(globalDefaults);
  const [saving, setSaving] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  useEffect(() => { if (thresholds) setTelDraft(thresholds); }, [thresholds]);
  useEffect(() => { if (globalDefaults) setGlobalDraft(globalDefaults); }, [globalDefaults]);

  const runSave = async (fn: () => Promise<string>, fallbackErr: string) => {
    setSaving(true);
    setStatusMsg(null);
    try { setStatusMsg(await fn()); }
    catch (err) { setStatusMsg(err instanceof Error ? err.message : fallbackErr); }
    finally { setSaving(false); }
  };

  const handleSaveThresholds = () => runSave(async () => {
    await props.onSaveThresholds(telDraft);
    return t('settings.savedThresholds');
  }, t('settings.errThresholds'));

  const handleSaveGlobals = () => globalDraft ? runSave(async () => {
    await props.onSaveGlobalDefaults(globalDraft);
    return t('settings.savedGlobals');
  }, t('settings.errGlobals')) : Promise.resolve();

  const handleApplyToAll = (applyAccent: boolean) => globalDraft ? runSave(async () => {
    await props.onSaveGlobalDefaults(globalDraft);
    await props.onApplyGlobalThemeToAll({ apply_accent: applyAccent, apply_corner_shape: true, apply_background_mode: false });
    return applyAccent
      ? t('settings.appliedAccentAndShape')
      : t('settings.appliedShape');
  }, t('settings.errApplyTheme')) : Promise.resolve();

  return (
    <div className="flex-1 overflow-y-auto p-6">
      <div className="max-w-5xl mx-auto flex flex-col gap-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-1 bg-[#121419] p-1 rounded-xl border border-[#222630]">
            {TABS.map(([key, labelKey]) => (
              <button
                key={key}
                type="button"
                onClick={() => { setSection(key); setStatusMsg(null); }}
                className={`px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer transition-colors ${
                  section === key ? 'bg-[#1E2128] text-[#F4F4F5]' : 'text-[#71717A] hover:text-[#D4D4D8]'
                }`}
              >
                {t(labelKey)}
              </button>
            ))}
          </div>

          {(section === 'defaults' || section === 'sidebar') && globalDraft && (
            <Button type="button" variant="primary" disabled={saving} onClick={handleSaveGlobals}>
              {saving ? t('settings.saving') : t('settings.saveGlobal')}
            </Button>
          )}
          {section === 'telemetry' && (
            <div className="flex items-center gap-2">
              <Button type="button" variant="secondary" onClick={() => setTelDraft(DEFAULT_THRESHOLDS)}>
                {t('settings.resetDefaults')}
              </Button>
              <Button type="button" variant="primary" disabled={saving} onClick={handleSaveThresholds}>
                {saving ? t('settings.saving') : t('settings.saveThresholds')}
              </Button>
            </div>
          )}
        </div>

        {statusMsg && (
          <div className="px-3.5 py-2 rounded-xl bg-[#16181D] border border-[#2A2E37] text-xs font-mono text-[#D4D4D8]">
            {statusMsg}
          </div>
        )}

        {section === 'defaults' && globalDraft && (
          <GlobalStyleDefaultsSection
            globalDraft={globalDraft} saving={saving} onChange={setGlobalDraft} onApplyToAll={handleApplyToAll}
          />
        )}
        {section === 'sidebar' && globalDraft && (
          <div className="flex flex-col gap-3">
            <p className="text-xs text-[#A1A1AA]">
              {t('settings.sidebarDesc')}
            </p>
            <GlobalSidebarEditor
              globals={globalDraft} catalog={props.catalog} audioOutputs={props.audioOutputs}
              onRefreshAudioOutputs={props.onRefreshAudioOutputs} onUploadNamedAsset={props.onUploadNamedAsset}
              onPickFolder={props.onPickFolder} onChange={setGlobalDraft}
            />
          </div>
        )}
        {section === 'telemetry' && (
          <TelemetryAlertsSection telemetry={telemetry} telDraft={telDraft} onChange={setTelDraft} />
        )}
        {section === 'devices' && (
          <DevicesTokenSection
            devices={devices} token={token}
            onConnectTablet={props.onConnectTablet}
            onInstallTabletApk={props.onInstallTabletApk}
          />
        )}
      </div>
    </div>
  );
}
