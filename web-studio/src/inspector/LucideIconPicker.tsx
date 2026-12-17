import { useRef, useState } from 'react';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import { LUCIDE_ICON_CATALOG } from '../icons/LucideIconCatalog';
import { renderLucideSvgToPngBlob } from '../icons/svgToPng';
import { VectorIcon } from '../icons/VectorIcon';

interface LucideIconPickerProps {
  iconName: string;
  showLabel: boolean;
  onUploadNamedAsset: (filename: string, data: Blob) => Promise<string>;
  onSelectIcon: (icon: { name: string; asset?: string; show_label: boolean; use_app_icon?: boolean }) => void;
}

export function LucideIconPicker({
  iconName,
  showLabel,
  onUploadNamedAsset,
  onSelectIcon,
}: LucideIconPickerProps) {
  const { t } = useI18n();
  const [iconQuery, setIconQuery] = useState('');
  const [uploadingIcon, setUploadingIcon] = useState(false);
  const iconGridRef = useRef<HTMLDivElement>(null);

  const q = iconQuery.trim().toLowerCase();
  const filteredIcons = LUCIDE_ICON_CATALOG.filter(
    (entry) =>
      !q ||
      entry.key.toLowerCase().includes(q) ||
      entry.label.toLowerCase().includes(q) ||
      entry.category.toLowerCase().includes(q),
  );

  const selectLucideIcon = async (key: string, builtinAndroid: boolean, btnEl: HTMLButtonElement) => {
    if (builtinAndroid) {
      onSelectIcon({ name: key, show_label: showLabel, use_app_icon: false });
      return;
    }
    const svg = btnEl.querySelector('svg');
    if (!svg) return;
    setUploadingIcon(true);
    try {
      const pngBlob = await renderLucideSvgToPngBlob(svg);
      const filename = `icon_lucide_${key}.png`;
      await onUploadNamedAsset(filename, pngBlob);
      onSelectIcon({ name: key, asset: filename, show_label: showLabel });
    } finally {
      setUploadingIcon(false);
    }
  };

  return (
    <Field label={t('icon.label')} hint={uploadingIcon ? t('icon.syncing') : iconName || t('icon.none')}>
      <input
        className={`${inputClass} mb-1.5`}
        value={iconQuery}
        onChange={(e) => setIconQuery(e.target.value)}
        placeholder={t('icon.searchPlaceholder')}
      />
      <div
        ref={iconGridRef}
        className="grid grid-cols-7 gap-1 max-h-40 overflow-y-auto p-1.5 rounded-xl bg-[#111317] border border-[#232730]"
      >
        {filteredIcons.map((entry) => {
          const active = entry.key === iconName;
          return (
            <button
              key={entry.key}
              type="button"
              title={`${entry.label} (${entry.category})`}
              onClick={(e) => void selectLucideIcon(entry.key, entry.builtinAndroid, e.currentTarget)}
              className={`p-1.5 rounded-lg flex items-center justify-center cursor-pointer border ${
                active
                  ? 'bg-[#FF5A1F]/20 border-[#FF5A1F] text-white'
                  : 'border-transparent text-[#A1A1AA] hover:bg-[#1E2128]'
              }`}
            >
              <VectorIcon name={entry.key} className="w-4 h-4" />
            </button>
          );
        })}
      </div>
    </Field>
  );
}
