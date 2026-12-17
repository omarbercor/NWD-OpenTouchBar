import { useEffect, useState } from 'react';
import { Button } from '../atoms/Button';
import { inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { InstalledApp, ProcessEntry } from '../types/studio';
import { ProcessListBody } from './ProcessListBody';

interface ProcessPickerModalProps {
  open: boolean;
  processes: ProcessEntry[];
  installedApps: InstalledApp[];
  selectedExes: string[];
  onRefreshRunning: () => void;
  onLoadInstalled: () => Promise<InstalledApp[]>;
  onPickExecutable: () => Promise<{ cancelled: boolean; app?: InstalledApp }>;
  onToggleExe: (exe: string) => void;
  onClose: () => void;
}

export function ProcessPickerModal({
  open, processes, installedApps, selectedExes,
  onRefreshRunning, onLoadInstalled, onPickExecutable, onToggleExe, onClose,
}: ProcessPickerModalProps) {
  const { t } = useI18n();
  const [tab, setTab] = useState<'running' | 'installed'>('installed');
  const [query, setQuery] = useState('');
  const [customExe, setCustomExe] = useState('');
  const [scanning, setScanning] = useState(false);

  useEffect(() => {
    if (open && installedApps.length === 0) {
      setScanning(true);
      void onLoadInstalled().finally(() => setScanning(false));
    }
  }, [open, installedApps.length, onLoadInstalled]);

  if (!open) return null;

  const isSelected = (exe: string) => selectedExes.some((s) => s.toLowerCase() === exe.toLowerCase());

  const addCustom = () => {
    const trimmed = customExe.trim();
    if (!trimmed) return;
    if (!isSelected(trimmed)) onToggleExe(trimmed);
    setCustomExe('');
  };

  const handleBrowse = async () => {
    const res = await onPickExecutable();
    if (!res.cancelled && res.app && !isSelected(res.app.exe_name)) onToggleExe(res.app.exe_name);
  };

  const q = query.trim().toLowerCase();
  const filteredRunning = processes.filter((p) => !q || p.exe_name.toLowerCase().includes(q) || p.window_title.toLowerCase().includes(q));
  const filteredInstalled = installedApps.filter((a) => !q || a.name.toLowerCase().includes(q) || a.exe_name.toLowerCase().includes(q));

  return (
    <div className="fixed inset-0 z-50 bg-black/75 flex items-center justify-center p-4">
      <div className="w-full max-w-xl rounded-2xl bg-[#16181D] border border-[#2A2E37] p-4 flex flex-col gap-3 max-h-[82vh]">
        <div className="flex items-center justify-between gap-2">
          <div>
            <h3 className="text-sm font-semibold">{t('picker.title')}</h3>
            <p className="text-[11px] text-[#71717A]">{t('picker.subtitle')}</p>
          </div>
          <Button size="sm" variant="secondary" onClick={handleBrowse}>{t('picker.browseExe')}</Button>
        </div>

        <div className="flex items-center justify-between gap-2">
          <div className="flex gap-1 bg-[#0E1013] p-1 rounded-xl border border-[#222630]">
            {(['installed', 'running'] as const).map((key) => (
              <button
                key={key} type="button" onClick={() => setTab(key)}
                className={`px-2.5 py-1 rounded-lg text-xs cursor-pointer ${tab === key ? 'bg-[#1E2128] text-white' : 'text-[#71717A]'}`}
              >
                {key === 'installed' ? t('picker.tabInstalled', { count: installedApps.length }) : t('picker.tabRunning', { count: processes.length })}
              </button>
            ))}
          </div>
          <Button
            size="sm" variant="ghost"
            onClick={() => {
              if (tab === 'running') onRefreshRunning();
              else { setScanning(true); void onLoadInstalled().finally(() => setScanning(false)); }
            }}
          >
            {scanning ? t('picker.scanning') : t('picker.refresh')}
          </Button>
        </div>

        <input
          className={inputClass} value={query} onChange={(e) => setQuery(e.target.value)}
          placeholder={t('picker.searchPlaceholder')}
        />

        <div className="overflow-y-auto flex-1 flex flex-col gap-1 pr-1 min-h-[220px]">
          <ProcessListBody
            tab={tab} scanning={scanning} installedApps={filteredInstalled}
            processes={filteredRunning} isSelected={isSelected} onToggleExe={onToggleExe}
          />
        </div>

        <div className="flex gap-2 pt-1 border-t border-[#222630]">
          <input
            className={inputClass} value={customExe} onChange={(e) => setCustomExe(e.target.value)}
            placeholder={t('picker.customPlaceholder')}
            onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addCustom(); } }}
          />
          <Button size="sm" variant="secondary" onClick={addCustom}>{t('picker.add')}</Button>
          <Button size="sm" variant="primary" onClick={onClose}>{t('picker.done')}</Button>
        </div>
      </div>
    </div>
  );
}
