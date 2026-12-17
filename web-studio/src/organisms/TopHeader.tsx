import { Badge } from '../atoms/Badge';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import type { ConnectedDevice, TelemetrySnapshot } from '../types/studio';

export type StudioTab = 'decks' | 'settings';

interface TopHeaderProps {
  activeTab: StudioTab;
  onTabChange: (tab: StudioTab) => void;
  telemetry: TelemetrySnapshot;
  devices: ConnectedDevice[];
  dirty: boolean;
  saving: boolean;
  notice: string | null;
  connectingTablet: boolean;
  onConnectTablet: () => void;
  onSaveProfile: () => void;
}

function severityTone(level?: string): 'neutral' | 'warn' | 'danger' {
  if (level === 'danger') return 'danger';
  if (level === 'warn') return 'warn';
  return 'neutral';
}

export function TopHeader({
  activeTab,
  onTabChange,
  telemetry,
  devices,
  dirty,
  saving,
  notice,
  connectingTablet,
  onConnectTablet,
  onSaveProfile,
}: TopHeaderProps) {
  const { lang, setLang, t } = useI18n();
  const cpu = telemetry.metrics.cpu_percent;
  const ram = telemetry.metrics.ram_percent;
  const gpuT = telemetry.metrics.gpu_temp_c;
  const levels = telemetry.levels ?? {};

  return (
    <header className="h-14 px-4 border-b border-[#222630] bg-[#121419] flex items-center justify-between gap-4 shrink-0">
      <div className="flex items-center gap-4">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-lg bg-[#1A1D24] border border-[#2A2F3A] flex items-center justify-center shrink-0">
            <img src="/icon.svg" alt="NWD: OpenTouchBar" className="w-5 h-5" />
          </div>
          <div>
            <div className="flex items-center gap-1.5">
              <span className="text-sm font-semibold leading-none tracking-tight">OpenTouchBar Studio</span>
              <span className="px-1.5 py-0.5 rounded bg-[#EF4035]/15 border border-[#EF4035]/40 text-[#EF4035] font-mono font-bold text-[9px] leading-none">
                BETA
              </span>
            </div>
            <div className="text-[10px] font-mono text-[#71717A] mt-0.5">No-Waste Devices · 127.0.0.1:9120</div>
          </div>
        </div>

        <nav className="flex items-center gap-1 bg-[#0E1013] p-1 rounded-xl border border-[#222630]">
          <button
            type="button"
            onClick={() => onTabChange('decks')}
            className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer transition-colors ${
              activeTab === 'decks'
                ? 'bg-[#1E2128] text-[#F4F4F5]'
                : 'text-[#71717A] hover:text-[#D4D4D8]'
            }`}
          >
            {t('header.tab.decks')}
          </button>
          <button
            type="button"
            onClick={() => onTabChange('settings')}
            className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer transition-colors ${
              activeTab === 'settings'
                ? 'bg-[#1E2128] text-[#F4F4F5]'
                : 'text-[#71717A] hover:text-[#D4D4D8]'
            }`}
          >
            {t('header.tab.settings')}
          </button>
        </nav>
      </div>

      <div className="flex items-center gap-2.5">
        <div className="hidden md:flex items-center gap-1.5">
          <Badge tone={severityTone(levels.cpu_percent)}>
            CPU {cpu !== undefined ? `${Math.round(cpu)}%` : '--%'}
          </Badge>
          <Badge tone={severityTone(levels.ram_percent)}>
            RAM {ram !== undefined ? `${Math.round(ram)}%` : '--%'}
          </Badge>
          <Badge tone={severityTone(levels.gpu_temp_c)}>
            GPU {gpuT !== undefined ? `${Math.round(gpuT)}°C` : '--°C'}
          </Badge>
        </div>

        <Badge tone={devices.length > 0 ? 'neutral' : 'warn'}>
          <span
            className={`w-1.5 h-1.5 rounded-full ${
              devices.length > 0 ? 'bg-[#71717A]' : 'bg-[#F59E0B]'
            }`}
          />
          {devices.length > 0 ? `${devices[0].device_model}` : t('header.noTablet')}
        </Badge>

        <div className="flex items-center bg-[#0E1013] p-0.5 rounded-lg border border-[#222630] text-[10px] font-mono">
          {(['en', 'es'] as const).map((code) => (
            <button
              key={code}
              type="button"
              onClick={() => setLang(code)}
              className={`px-1.5 py-0.5 rounded cursor-pointer uppercase ${
                lang === code ? 'bg-[#1E2128] text-[#F4F4F5] font-semibold' : 'text-[#71717A] hover:text-[#D4D4D8]'
              }`}
            >
              {code}
            </button>
          ))}
        </div>

        <Button
          type="button"
          size="sm"
          variant="secondary"
          disabled={connectingTablet}
          onClick={onConnectTablet}
        >
          {connectingTablet ? t('header.connectingTablet') : t('header.startTablet')}
        </Button>

        {notice && <span className="text-[11px] font-mono text-[#A1A1AA]">{notice}</span>}

        {activeTab === 'decks' && (
          <Button
            type="button"
            variant="primary"
            disabled={!dirty || saving}
            onClick={onSaveProfile}
          >
            {saving ? t('header.syncing') : dirty ? t('header.saveToTablet') : t('header.synced')}
          </Button>
        )}
      </div>
    </header>
  );
}
