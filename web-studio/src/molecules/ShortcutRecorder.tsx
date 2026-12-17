import { useEffect, useState } from 'react';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import type { KeyGroup } from '../types/studio';

interface ShortcutRecorderProps {
  keys: string[];
  keyGroups: KeyGroup[];
  onChange: (keys: string[]) => void;
}

export function normalizeBrowserKey(e: KeyboardEvent): string | null {
  const k = e.key;
  if (k === 'Control') return e.location === 2 ? 'RCtrl' : 'Ctrl';
  if (k === 'Shift') return e.location === 2 ? 'RShift' : 'Shift';
  if (k === 'Alt') return e.location === 2 ? 'RAlt' : 'Alt';
  if (k === 'Meta') return 'Win';
  if (k === ' ') return 'Space';
  if (k === 'Escape') return 'Esc';
  if (k === 'ArrowLeft') return 'Left';
  if (k === 'ArrowRight') return 'Right';
  if (k === 'ArrowUp') return 'Up';
  if (k === 'ArrowDown') return 'Down';
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(k)) return k;
  if (k.length === 1) return k.toUpperCase();
  const allowed = ['Tab', 'Enter', 'Backspace', 'Insert', 'Delete', 'Home', 'End', 'PageUp', 'PageDown'];
  return allowed.includes(k) ? k : null;
}

export function ShortcutRecorder({ keys, keyGroups, onChange }: ShortcutRecorderProps) {
  const { t } = useI18n();
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const combo: string[] = [];
      if (e.ctrlKey) combo.push('Ctrl');
      if (e.shiftKey) combo.push('Shift');
      if (e.altKey) combo.push('Alt');
      if (e.metaKey) combo.push('Win');

      const main = normalizeBrowserKey(e);
      if (main && !['Ctrl', 'RCtrl', 'Shift', 'RShift', 'Alt', 'RAlt', 'Win'].includes(main)) {
        combo.push(main);
        onChange(combo);
        setRecording(false);
      } else if (combo.length > 0) {
        onChange(combo);
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [recording, onChange]);

  const appendKey = (k: string) => {
    if (!keys.includes(k)) {
      onChange([...keys, k]);
    }
  };

  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-1.5 min-h-[36px] p-2 bg-[#111317] border border-[#2A2E37] rounded-lg">
        {keys.length === 0 ? (
          <span className="text-[11px] text-[#52525B] font-mono">{t('shortcut.noKeys')}</span>
        ) : (
          keys.map((k, idx) => (
            <button
              key={`${k}-${idx}`}
              type="button"
              onClick={() => onChange(keys.filter((_, i) => i !== idx))}
              title={t('shortcut.removeTitle')}
              className="px-2 py-0.5 rounded bg-[#1E2128] border border-[#323742] text-[11px] font-mono text-[#F4F4F5] hover:border-[#EF4444]"
            >
              {k} ×
            </button>
          ))
        )}
      </div>

      <div className="flex items-center gap-2">
        <Button
          type="button"
          size="sm"
          variant={recording ? 'primary' : 'secondary'}
          onClick={() => setRecording((v) => !v)}
        >
          {recording ? t('shortcut.recording') : t('shortcut.record')}
        </Button>
        {keys.length > 0 && (
          <Button type="button" size="sm" variant="ghost" onClick={() => onChange([])}>
            {t('shortcut.clear')}
          </Button>
        )}
      </div>

      <div className="flex flex-col gap-1.5 pt-1">
        {keyGroups.slice(0, 4).map((grp) => (
          <div key={grp.group} className="flex flex-wrap items-center gap-1">
            <span className="text-[10px] font-mono text-[#71717A] w-16 shrink-0">{grp.group}:</span>
            {grp.keys.slice(0, 12).map((k) => (
              <button
                key={k}
                type="button"
                onClick={() => appendKey(k)}
                className="px-1.5 py-0.5 rounded bg-[#181B21] border border-[#272B34] text-[10px] font-mono text-[#D4D4D8] hover:border-[#FF5A1F]"
              >
                {k}
              </button>
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
