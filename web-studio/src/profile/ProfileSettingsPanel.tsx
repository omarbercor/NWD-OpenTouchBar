import { useState } from 'react';
import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import { ProcessPickerModal } from '../molecules/ProcessPickerModal';
import type { GlobalDefaults, InstalledApp, ProcessEntry, Profile } from '../types/studio';
import { isGlobalAccent, resolveEffectiveAccent } from '../utils/themeHelpers';
import { BackgroundSection } from './BackgroundSection';
import { SidebarModeSection } from './SidebarModeSection';

interface ProfileSettingsPanelProps {
  profile: Profile;
  globalDefaults: GlobalDefaults | null;
  assets: string[];
  processes: ProcessEntry[];
  installedApps: InstalledApp[];
  onRefreshProcesses: () => void;
  onLoadInstalledApps: () => Promise<InstalledApp[]>;
  onPickExecutable: () => Promise<{ cancelled: boolean; app?: InstalledApp }>;
  onUploadAsset: (file: File) => Promise<string>;
  onSelectSidebarItem: (id: string) => void;
  onChange: (next: Profile) => void;
}

const ACCENT_PRESETS = ['#FF5A1F', '#38BDF8', '#007ACC', '#D4AF37', '#22C55E', '#A855F7'];

export function ProfileSettingsPanel({
  profile,
  globalDefaults,
  assets,
  processes,
  installedApps,
  onRefreshProcesses,
  onLoadInstalledApps,
  onPickExecutable,
  onUploadAsset,
  onSelectSidebarItem,
  onChange,
}: ProfileSettingsPanelProps) {
  const { t } = useI18n();
  const [pickerOpen, setPickerOpen] = useState(false);

  const activeExes =
    profile.target_exes.length > 0 ? profile.target_exes : profile.target_exe ? [profile.target_exe] : [];

  const toggleExe = (exe: string) => {
    const exists = activeExes.some((s) => s.toLowerCase() === exe.toLowerCase());
    const nextList = exists ? activeExes.filter((s) => s.toLowerCase() !== exe.toLowerCase()) : [...activeExes, exe];
    onChange({ ...profile, target_exe: nextList[0] ?? null, target_exes: nextList });
  };

  const clampGrid = (val: string, max: number) => Math.max(1, Math.min(max, Number(val) || 1));
  const globalAccent = globalDefaults?.accent_color ?? '#FF5A1F';
  const usingGlobalAccent = isGlobalAccent(profile.theme);
  const effectiveAccent = resolveEffectiveAccent(profile.theme, globalDefaults);

  return (
    <div className="p-4 flex flex-col gap-3.5">
      <Field label={t('profile.name')}>
        <input className={inputClass} value={profile.name} onChange={(e) => onChange({ ...profile, name: e.target.value })} />
      </Field>

      {profile.id !== 'default' && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-mono uppercase tracking-wider text-[#A1A1AA]">{t('profile.targetApps')}</span>
            <Button type="button" size="sm" variant="secondary" onClick={() => setPickerOpen(true)}>
              {t('profile.findApp')}
            </Button>
          </div>
          <div className="flex flex-wrap gap-1">
            {activeExes.length === 0 ? (
              <span className="text-[11px] text-[#71717A] font-mono">{t('profile.noExe')}</span>
            ) : (
              activeExes.map((exe) => (
                <button
                  key={exe}
                  type="button"
                  onClick={() => toggleExe(exe)}
                  className="px-2 py-0.5 rounded bg-[#1E2128] border border-[#2F3542] text-[11px] font-mono hover:border-[#EF4444]"
                >
                  {exe} ×
                </button>
              ))
            )}
          </div>
        </div>
      )}

      <div className="grid grid-cols-2 gap-2">
        <Field label={t('profile.rows')}>
          <input
            type="number" min={1} max={6} className={inputClass} value={profile.grid.rows}
            onChange={(e) => onChange({ ...profile, grid: { ...profile.grid, rows: clampGrid(e.target.value, 6) } })}
          />
        </Field>
        <Field label={t('profile.columns')}>
          <input
            type="number" min={1} max={8} className={inputClass} value={profile.grid.cols}
            onChange={(e) => onChange({ ...profile, grid: { ...profile.grid, cols: clampGrid(e.target.value, 8) } })}
          />
        </Field>
      </div>

      <Field label={t('profile.accentColor')} hint={usingGlobalAccent ? t('profile.accentGlobalHint', { hex: globalAccent }) : effectiveAccent}>
        <div className="flex items-center gap-1.5 flex-wrap">
          <button
            type="button"
            onClick={() =>
              onChange({
                ...profile,
                theme: { ...profile.theme, inherit_global_accent: true, accent_color: globalAccent },
              })
            }
            className={`px-2.5 h-6 rounded-full flex items-center gap-1.5 text-[11px] font-mono cursor-pointer border-2 bg-[#1E2128] ${
              usingGlobalAccent ? 'border-white text-white' : 'border-[#2F3542] text-[#A1A1AA]'
            }`}
            title={t('profile.accentGlobalTitle', { hex: globalAccent })}
          >
            <span className="w-2.5 h-2.5 rounded-full" style={{ backgroundColor: globalAccent }} />
            {t('profile.globalBtn')}
          </button>
          {ACCENT_PRESETS.map((hex) => (
            <button
              key={hex} type="button" style={{ backgroundColor: hex }}
              onClick={() =>
                onChange({
                  ...profile,
                  theme: { ...profile.theme, inherit_global_accent: false, accent_color: hex },
                })
              }
              className={`w-6 h-6 rounded-full cursor-pointer border-2 ${
                !usingGlobalAccent && profile.theme.accent_color.toLowerCase() === hex.toLowerCase()
                  ? 'border-white'
                  : 'border-transparent'
              }`}
            />
          ))}
          <input
            type="color" value={effectiveAccent} className="w-7 h-6 bg-transparent cursor-pointer"
            onChange={(e) =>
              onChange({
                ...profile,
                theme: { ...profile.theme, inherit_global_accent: false, accent_color: e.target.value },
              })
            }
          />
        </div>
      </Field>

      <BackgroundSection profile={profile} assets={assets} onUploadAsset={onUploadAsset} onChange={onChange} />

      <Field label={t('profile.cornerShape')}>
        <select
          className={inputClass} value={profile.theme.corner_shape}
          onChange={(e) => onChange({ ...profile, theme: { ...profile.theme, corner_shape: e.target.value } })}
        >
          <option value="squircle">{t('profile.cornerSquircle')}</option>
          <option value="rounded">{t('profile.cornerRounded')}</option>
          <option value="sharp">{t('profile.cornerSharp')}</option>
        </select>
      </Field>

      <SidebarModeSection profile={profile} globalDefaults={globalDefaults} onSelectSidebarItem={onSelectSidebarItem} onChange={onChange} />

      <ProcessPickerModal
        open={pickerOpen} processes={processes} installedApps={installedApps} selectedExes={activeExes}
        onRefreshRunning={onRefreshProcesses} onLoadInstalled={onLoadInstalledApps}
        onPickExecutable={onPickExecutable} onToggleExe={toggleExe} onClose={() => setPickerOpen(false)}
      />
    </div>
  );
}
