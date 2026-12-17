import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { BackgroundMode, GlobalDefaults } from '../types/studio';

interface GlobalStyleDefaultsSectionProps {
  globalDraft: GlobalDefaults;
  saving: boolean;
  onChange: (next: GlobalDefaults) => void;
  onApplyToAll: (applyAccent: boolean) => Promise<void>;
}

const ACCENT_PRESETS = ['#FF5A1F', '#38BDF8', '#007ACC', '#D4AF37', '#22C55E', '#A855F7'];

export function GlobalStyleDefaultsSection({
  globalDraft,
  saving,
  onChange,
  onApplyToAll,
}: GlobalStyleDefaultsSectionProps) {
  const { t } = useI18n();
  return (
    <div className="p-5 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-4">
      <div>
        <h2 className="text-base font-semibold">{t('gstyle.title')}</h2>
        <p className="text-xs text-[#A1A1AA]">
          {t('gstyle.descPre')} <strong>{t('gstyle.descBold')}</strong> {t('gstyle.descPost')}
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <Field label={t('gstyle.accent')}>
          <div className="flex items-center gap-2 flex-wrap">
            {ACCENT_PRESETS.map((hex) => (
              <button
                key={hex}
                type="button"
                onClick={() => onChange({ ...globalDraft, accent_color: hex })}
                style={{ backgroundColor: hex }}
                className={`w-7 h-7 rounded-full cursor-pointer border-2 ${
                  globalDraft.accent_color.toLowerCase() === hex.toLowerCase()
                    ? 'border-white'
                    : 'border-transparent'
                }`}
              />
            ))}
            <input
              type="color"
              value={globalDraft.accent_color}
              onChange={(e) => onChange({ ...globalDraft, accent_color: e.target.value })}
              className="w-8 h-7 bg-transparent cursor-pointer"
            />
          </div>
        </Field>

        <Field label={t('gstyle.corner')}>
          <select
            className={inputClass}
            value={globalDraft.corner_shape}
            onChange={(e) => onChange({ ...globalDraft, corner_shape: e.target.value })}
          >
            <option value="squircle">{t('gstyle.cornerSquircle')}</option>
            <option value="rounded">{t('profile.cornerRounded')}</option>
            <option value="sharp">{t('profile.cornerSharp')}</option>
          </select>
        </Field>

        <Field label={t('gstyle.bgMode')}>
          <select
            className={inputClass}
            value={globalDraft.background_mode}
            onChange={(e) =>
              onChange({ ...globalDraft, background_mode: e.target.value as BackgroundMode })
            }
          >
            <option value="desktop_wallpaper">{t('bg.modeDesktop')}</option>
            <option value="solid">{t('bg.modeSolid')}</option>
            <option value="image">{t('gstyle.bgImage')}</option>
          </select>
        </Field>

        <Field
          label={t('gstyle.scrim')}
          hint={`${Math.round(globalDraft.overlay_opacity * 100)}%`}
        >
          <input
            type="range"
            min={0}
            max={0.9}
            step={0.05}
            value={globalDraft.overlay_opacity}
            onChange={(e) => onChange({ ...globalDraft, overlay_opacity: Number(e.target.value) })}
            className="accent-[#FF5A1F]"
          />
        </Field>
      </div>

      <div className="pt-3 border-t border-[#222630] flex flex-wrap gap-2">
        <Button
          type="button"
          size="sm"
          variant="secondary"
          disabled={saving}
          onClick={() => void onApplyToAll(false)}
        >
          {t('gstyle.applyShape')}
        </Button>
        <Button
          type="button"
          size="sm"
          variant="secondary"
          disabled={saving}
          onClick={() => void onApplyToAll(true)}
        >
          {t('gstyle.applyBoth')}
        </Button>
      </div>
    </div>
  );
}
