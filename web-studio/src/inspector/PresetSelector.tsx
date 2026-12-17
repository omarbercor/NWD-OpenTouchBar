import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { DeckItem, PresetCatalogEntry } from '../types/studio';
import { applyBuiltInPreset, supportsNativeAppIcon } from './actionPresets';

interface PresetSelectorProps {
  item: DeckItem;
  presets: PresetCatalogEntry[];
  onChange: (next: DeckItem) => void;
}

export function PresetSelector({ item, presets, onChange }: PresetSelectorProps) {
  const { t } = useI18n();
  const categories = Array.from(new Set(presets.map((p) => p.category)));
  const useNativeAppIcon =
    typeof item.icon === 'object' && item.icon ? item.icon.use_app_icon !== false : true;

  const handlePresetChange = (presetId: string) => {
    if (!presetId) {
      onChange({ ...item, preset: undefined });
      return;
    }
    const found = presets.find((p) => p.id === presetId);
    if (found) {
      onChange(applyBuiltInPreset(item, found));
    }
  };

  const toggleUseNativeIcon = (checked: boolean) => {
    const prevObj = typeof item.icon === 'object' && item.icon ? item.icon : {};
    onChange({
      ...item,
      icon: { ...prevObj, use_app_icon: checked ? undefined : false },
      icon_hash: checked ? item.icon_hash : null,
    });
  };

  return (
    <div className="flex flex-col gap-2">
      {presets.length > 0 && (
        <Field label={t('preset.label')} hint={item.preset ? t('preset.standardized') : t('preset.custom')}>
          <select
            className={inputClass}
            value={item.preset ?? ''}
            onChange={(e) => handlePresetChange(e.target.value)}
          >
            <option value="">{t('preset.customOption')}</option>
            {categories.map((cat) => (
              <optgroup key={cat} label={cat}>
                {presets
                  .filter((p) => p.category === cat)
                  .map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.label} ({p.id})
                    </option>
                  ))}
              </optgroup>
            ))}
          </select>
        </Field>
      )}

      {supportsNativeAppIcon(item.action) && (
        <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
          <input
            type="checkbox"
            checked={useNativeAppIcon}
            onChange={(e) => toggleUseNativeIcon(e.target.checked)}
            className="accent-[#FF5A1F]"
          />
          {t('preset.useNativeIcon')}
        </label>
      )}
    </div>
  );
}
