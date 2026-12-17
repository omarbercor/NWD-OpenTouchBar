import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { DeckItem, GlobalDefaults, Profile } from '../types/studio';

interface SidebarModeSectionProps {
  profile: Profile;
  globalDefaults: GlobalDefaults | null;
  onSelectSidebarItem: (id: string) => void;
  onChange: (next: Profile) => void;
}

export function SidebarModeSection({
  profile,
  globalDefaults,
  onSelectSidebarItem,
  onChange,
}: SidebarModeSectionProps) {
  const { t } = useI18n();
  const switchSidebarMode = (inheritGlobal: boolean) => {
    if (inheritGlobal) {
      onChange({ ...profile, inherit_global_sidebar: true });
      return;
    }
    const seeded =
      profile.sidebar && profile.sidebar.items.length > 0
        ? profile.sidebar
        : structuredClone(globalDefaults?.default_sidebar ?? { visible: true, items: [] });
    onChange({ ...profile, inherit_global_sidebar: false, sidebar: seeded });
  };

  const addCustomSidebarButton = () => {
    const current = profile.sidebar ?? { visible: true, items: [] };
    const id = `btn_side_${Date.now().toString(36).slice(-4)}`;
    const newItem: DeckItem = {
      id,
      row: current.items.length,
      col: 0,
      row_span: 1,
      col_span: 1,
      type: 'button',
      label: 'SIDE BTN',
      icon: { name: 'sparkle', show_label: false },
      action: { kind: 'shortcut', keys: ['Ctrl', '0'] },
    };
    onChange({
      ...profile,
      inherit_global_sidebar: false,
      sidebar: { visible: true, items: [...current.items, newItem] },
    });
    onSelectSidebarItem(id);
  };

  return (
    <div className="pt-2 border-t border-[#222630] flex flex-col gap-2">
      <Field label={t('sb.rightSidebar')}>
        <select
          className={inputClass}
          value={profile.inherit_global_sidebar ? 'global' : 'custom'}
          onChange={(e) => switchSidebarMode(e.target.value === 'global')}
        >
          <option value="global">{t('sb.useGlobal')}</option>
          <option value="custom">{t('sb.useCustom')}</option>
        </select>
      </Field>

      {!profile.inherit_global_sidebar && (
        <div className="flex flex-col gap-2">
          <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
            <input
              type="checkbox"
              checked={profile.sidebar?.visible !== false}
              onChange={(e) =>
                onChange({
                  ...profile,
                  sidebar: {
                    visible: e.target.checked,
                    items: profile.sidebar?.items ?? [],
                  },
                })
              }
              className="accent-[#FF5A1F]"
            />
            {t('sb.showInApp')}
          </label>
          <Button type="button" size="sm" variant="secondary" onClick={addCustomSidebarButton}>
            {t('sb.addCustomBtn')}
          </Button>
        </div>
      )}
    </div>
  );
}
