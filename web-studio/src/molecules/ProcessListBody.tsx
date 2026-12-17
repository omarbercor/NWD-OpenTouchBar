import { useI18n } from '../i18n/I18nContext';
import type { InstalledApp, ProcessEntry } from '../types/studio';

interface ProcessListBodyProps {
  tab: 'running' | 'installed';
  scanning: boolean;
  installedApps: InstalledApp[];
  processes: ProcessEntry[];
  isSelected: (exe: string) => boolean;
  onToggleExe: (exe: string) => void;
}

export function ProcessListBody({
  tab,
  scanning,
  installedApps,
  processes,
  isSelected,
  onToggleExe,
}: ProcessListBodyProps) {
  const { t } = useI18n();
  if (tab === 'installed') {
    if (installedApps.length === 0) {
      return (
        <div className="text-xs font-mono text-[#71717A] py-8 text-center">
          {scanning ? t('picker.scanningList') : t('picker.noMatch')}
        </div>
      );
    }
    return (
      <>
        {installedApps.map((app) => {
          const checked = isSelected(app.exe_name);
          return (
            <button
              key={`${app.exe_name}-${app.exe_path}`}
              type="button"
              onClick={() => onToggleExe(app.exe_name)}
              className={`flex items-center justify-between px-3 py-2 rounded-xl border text-left transition-colors cursor-pointer ${
                checked
                  ? 'bg-[#FF5A1F]/15 border-[#FF5A1F]/50 text-[#F4F4F5]'
                  : 'bg-[#111317] border-[#232730] text-[#D4D4D8] hover:border-[#3A3F4B]'
              }`}
            >
              <div className="min-w-0">
                <div className="text-xs font-semibold truncate">{app.name}</div>
                <div className="text-[11px] font-mono text-[#A1A1AA] truncate">
                  {app.exe_name} · <span className="text-[#52525B]">{app.exe_path}</span>
                </div>
              </div>
              <span className="text-[11px] font-mono ml-2 shrink-0">
                {checked ? t('picker.selected') : t('picker.select')}
              </span>
            </button>
          );
        })}
      </>
    );
  }

  return (
    <>
      {processes.map((proc) => {
        const checked = isSelected(proc.exe_name);
        return (
          <button
            key={proc.exe_name}
            type="button"
            onClick={() => onToggleExe(proc.exe_name)}
            className={`flex items-center justify-between px-3 py-2 rounded-xl border text-left transition-colors cursor-pointer ${
              checked
                ? 'bg-[#FF5A1F]/15 border-[#FF5A1F]/50 text-[#F4F4F5]'
                : 'bg-[#111317] border-[#232730] text-[#D4D4D8] hover:border-[#3A3F4B]'
            }`}
          >
            <div className="min-w-0">
              <div className="text-xs font-mono font-semibold truncate">{proc.exe_name}</div>
              <div className="text-[11px] text-[#71717A] truncate">{proc.window_title}</div>
            </div>
            <span className="text-[11px] font-mono ml-2 shrink-0">
              {checked ? t('picker.selected') : t('picker.select')}
            </span>
          </button>
        );
      })}
    </>
  );
}
