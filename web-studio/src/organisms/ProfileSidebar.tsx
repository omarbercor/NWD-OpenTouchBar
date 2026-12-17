import { useState } from 'react';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import { CreateProfileForm } from '../molecules/CreateProfileForm';
import type { GlobalDefaults, Profile } from '../types/studio';
import { resolveEffectiveAccent } from '../utils/themeHelpers';

interface ProfileSidebarProps {
  profiles: Profile[];
  globalDefaults: GlobalDefaults | null;
  selectedId: string;
  onSelect: (id: string) => void;
  onCreate: (profile: Profile) => Promise<void>;
  onOpenImport: () => void;
  onDelete: (id: string) => Promise<void>;
}

export function ProfileSidebar({
  profiles,
  globalDefaults,
  selectedId,
  onSelect,
  onCreate,
  onOpenImport,
  onDelete,
}: ProfileSidebarProps) {
  const { t } = useI18n();
  const [creating, setCreating] = useState(false);

  return (
    <aside className="w-60 border-r border-[#222630] bg-[#121419] flex flex-col shrink-0">
      <div className="p-3 border-b border-[#222630] flex items-center justify-between gap-1.5">
        <span className="text-[11px] font-mono uppercase tracking-wider text-[#A1A1AA] truncate">
          {t('sidebar.profilesCount', { count: profiles.length })}
        </span>
        <div className="flex items-center gap-1 shrink-0">
          <Button size="sm" variant="ghost" onClick={onOpenImport}>
            {t('sidebar.import')}
          </Button>
          <Button size="sm" variant="secondary" onClick={() => setCreating((v) => !v)}>
            {creating ? t('sidebar.cancel') : t('sidebar.new')}
          </Button>
        </div>
      </div>

      {creating && (
        <CreateProfileForm
          profiles={profiles}
          globalDefaults={globalDefaults}
          onCreate={onCreate}
          onDone={() => setCreating(false)}
        />
      )}

      <div className="flex-1 overflow-y-auto p-2 flex flex-col gap-1">
        {profiles.map((p) => {
          const active = p.id === selectedId;
          const exeLabel = p.target_exes.length > 0
            ? p.target_exes.join(', ')
            : p.target_exe || t('sidebar.fallbackApps');
          return (
            <div
              key={p.id}
              onClick={() => onSelect(p.id)}
              className={`group flex items-center justify-between gap-2 px-2.5 py-2 rounded-xl border cursor-pointer transition-colors ${
                active
                  ? 'bg-[#1E2128] border-[#343946]'
                  : 'bg-transparent border-transparent hover:bg-[#171A20]'
              }`}
            >
              <div className="flex items-center gap-2.5 min-w-0">
                <span
                  className="w-2.5 h-2.5 rounded-full shrink-0"
                  style={{ backgroundColor: resolveEffectiveAccent(p.theme, globalDefaults) }}
                />
                <div className="min-w-0">
                  <div className="text-xs font-medium text-[#F4F4F5] truncate">{p.name}</div>
                  <div className="text-[10px] font-mono text-[#71717A] truncate">{exeLabel}</div>
                </div>
              </div>
              {p.id !== 'default' && (
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    void onDelete(p.id);
                  }}
                  title={t('sidebar.deleteTitle')}
                  className="opacity-0 group-hover:opacity-100 text-xs text-[#71717A] hover:text-[#EF4444] px-1 cursor-pointer"
                >
                  ×
                </button>
              )}
            </div>
          );
        })}
      </div>
    </aside>
  );
}
