import { useState } from 'react';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { BackgroundMode, Profile } from '../types/studio';

interface BackgroundSectionProps {
  profile: Profile;
  assets: string[];
  onUploadAsset: (file: File) => Promise<string>;
  onChange: (next: Profile) => void;
}

const SOLID_BG_PRESETS = ['#111214', '#18181B', '#0F172A', '#1E1B4B', '#14532D', '#450A0A', '#422006'];

export function BackgroundSection({
  profile,
  assets,
  onUploadAsset,
  onChange,
}: BackgroundSectionProps) {
  const { t } = useI18n();
  const [uploading, setUploading] = useState(false);

  const handleFileUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setUploading(true);
    try {
      const saved = await onUploadAsset(file);
      onChange({
        ...profile,
        theme: {
          ...profile.theme,
          background_mode: 'image',
          background_asset: saved,
        },
      });
    } finally {
      setUploading(false);
      e.target.value = '';
    }
  };

  return (
    <>
      <Field label={t('bg.mode')}>
        <select
          className={inputClass}
          value={profile.theme.background_mode}
          onChange={(e) =>
            onChange({
              ...profile,
              theme: { ...profile.theme, background_mode: e.target.value as BackgroundMode },
            })
          }
        >
          <option value="desktop_wallpaper">{t('bg.modeDesktop')}</option>
          <option value="image">{t('bg.modeImage')}</option>
          <option value="solid">{t('bg.modeSolid')}</option>
        </select>
      </Field>

      {profile.theme.background_mode === 'solid' && (
        <Field label={t('bg.solidColor')}>
          <div className="flex items-center gap-1.5 flex-wrap">
            {SOLID_BG_PRESETS.map((hex) => (
              <button
                key={hex}
                type="button"
                onClick={() =>
                  onChange({
                    ...profile,
                    theme: { ...profile.theme, background_color: hex },
                  })
                }
                style={{ backgroundColor: hex }}
                className={`w-6 h-6 rounded-full cursor-pointer border-2 ${
                  (profile.theme.background_color || '#111214').toLowerCase() === hex.toLowerCase()
                    ? 'border-white'
                    : 'border-[#2E323D]'
                }`}
              />
            ))}
            <input
              type="color"
              value={profile.theme.background_color || '#111214'}
              onChange={(e) =>
                onChange({
                  ...profile,
                  theme: { ...profile.theme, background_color: e.target.value },
                })
              }
              className="w-7 h-6 bg-transparent cursor-pointer"
            />
            <input
              type="text"
              value={profile.theme.background_color || '#111214'}
              onChange={(e) =>
                onChange({
                  ...profile,
                  theme: { ...profile.theme, background_color: e.target.value },
                })
              }
              className={`${inputClass} w-24 font-mono text-xs`}
              placeholder="#111214"
            />
          </div>
        </Field>
      )}

      {profile.theme.background_mode === 'image' && (
        <div className="flex flex-col gap-2">
          <Field label={t('bg.asset')}>
            <select
              className={inputClass}
              value={profile.theme.background_asset ?? ''}
              onChange={(e) =>
                onChange({
                  ...profile,
                  theme: { ...profile.theme, background_asset: e.target.value || null },
                })
              }
            >
              <option value="">{t('bg.selectAsset')}</option>
              {assets.map((a) => (
                <option key={a} value={a}>
                  {a}
                </option>
              ))}
            </select>
          </Field>
          <label className="inline-flex items-center justify-center px-3 py-1.5 rounded-xl bg-[#1E2128] border border-[#2A2E37] text-xs cursor-pointer hover:bg-[#272B34]">
            {uploading ? t('bg.uploading') : t('bg.uploadNew')}
            <input type="file" accept="image/*" className="hidden" onChange={handleFileUpload} />
          </label>
        </div>
      )}
    </>
  );
}
