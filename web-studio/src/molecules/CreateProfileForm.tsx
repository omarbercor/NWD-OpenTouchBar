import React, { useState } from 'react';
import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { GlobalDefaults, Profile } from '../types/studio';

interface CreateProfileFormProps {
  profiles: Profile[];
  globalDefaults: GlobalDefaults | null;
  onCreate: (profile: Profile) => Promise<void>;
  onDone: () => void;
}

export function CreateProfileForm({
  profiles,
  globalDefaults,
  onCreate,
  onDone,
}: CreateProfileFormProps) {
  const { t } = useI18n();
  const [newName, setNewName] = useState('');
  const [newExe, setNewExe] = useState('');
  const [preset, setPreset] = useState<'2x4' | '3x4' | '3x5'>('2x4');
  const [busy, setBusy] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = newName.trim();
    if (!trimmed) return;
    const id = trimmed.toLowerCase().replace(/[^a-z0-9_-]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 48);
    if (!id) return;

    const [rows, cols] = preset === '3x5' ? [3, 5] : preset === '3x4' ? [3, 4] : [2, 4];
    const exe = newExe.trim() || null;

    setBusy(true);
    try {
      await onCreate({
        schema_version: 1,
        id,
        name: trimmed,
        target_exe: exe,
        target_exes: exe ? [exe] : [],
        grid: { rows, cols, gap_px: 12 },
        inherit_global_sidebar: true,
        sidebar: globalDefaults?.default_sidebar ?? profiles.find((p) => p.id === 'default')?.sidebar ?? null,
        idle_mode: { renderer: 'braun_clock', after_seconds: 300 },
        theme: {
          background_mode: globalDefaults?.background_mode ?? 'desktop_wallpaper',
          background_color: globalDefaults?.background_color ?? '#111214',
          background_asset: (globalDefaults?.background_mode ?? 'desktop_wallpaper') === 'desktop_wallpaper' ? 'desktop_wallpaper.jpg' : null,
          background_hash: null,
          overlay_opacity: globalDefaults?.overlay_opacity ?? 0.55,
          inherit_global_accent: true,
          accent_color: globalDefaults?.accent_color ?? '#FF5A1F',
          corner_shape: globalDefaults?.corner_shape ?? 'squircle',
          font_style: 'monospace',
        },
        items: [],
      });
      onDone();
    } finally {
      setBusy(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="p-3 border-b border-[#222630] bg-[#0E1013] flex flex-col gap-2">
      <Field label={t('create.profileName')}>
        <input className={inputClass} value={newName} onChange={(e) => setNewName(e.target.value)} placeholder={t('create.namePlaceholder')} required />
      </Field>
      <Field label={t('create.targetExe')}>
        <input className={inputClass} value={newExe} onChange={(e) => setNewExe(e.target.value)} placeholder="Photoshop.exe" />
      </Field>
      <Field label={t('create.gridLayout')}>
        <select className={inputClass} value={preset} onChange={(e) => setPreset(e.target.value as '2x4' | '3x4' | '3x5')}>
          <option value="2x4">{t('create.grid2x4')}</option>
          <option value="3x4">{t('create.grid3x4')}</option>
          <option value="3x5">{t('create.grid3x5')}</option>
        </select>
      </Field>
      <Button type="submit" size="sm" variant="primary" disabled={busy}>
        {t('create.submit')}
      </Button>
    </form>
  );
}
