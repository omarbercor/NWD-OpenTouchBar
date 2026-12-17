import { useState } from 'react';
import { Button } from '../atoms/Button';
import { inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { KeyGroup, MacroStep } from '../types/studio';
import { ShortcutRecorder } from './ShortcutRecorder';

interface MacroStepEditorProps {
  steps: MacroStep[];
  keyGroups: KeyGroup[];
  onChange: (steps: MacroStep[]) => void;
}

export function MacroStepEditor({ steps, keyGroups, onChange }: MacroStepEditorProps) {
  const { t } = useI18n();
  const [chordDraft, setChordDraft] = useState<string[]>(['Ctrl', '0']);

  const updateStep = (idx: number, patch: Partial<MacroStep>) => {
    onChange(steps.map((s, i) => (i === idx ? { ...s, ...patch } : s)));
  };

  const insertChordAsMacro = () => {
    if (chordDraft.length === 0) return;
    const mods = chordDraft.slice(0, -1);
    const main = chordDraft[chordDraft.length - 1];
    const built: MacroStep[] = [
      ...mods.map((k) => ({ key: k, event: 'down' as const, delay_ms: 20 })),
      { key: main, event: 'tap' as const, delay_ms: 15 },
      ...mods
        .slice()
        .reverse()
        .map((k, idx) => ({ key: k, event: 'up' as const, delay_ms: idx === mods.length - 1 ? 0 : 15 })),
    ];
    onChange([...steps, ...built]);
  };

  return (
    <div className="flex flex-col gap-3">
      <div className="p-2.5 rounded-xl bg-[#111317] border border-[#232730] flex flex-col gap-2">
        <div className="text-[10px] font-mono uppercase tracking-wider text-[#A1A1AA]">
          {t('macro.quickInsert')}
        </div>
        <ShortcutRecorder keys={chordDraft} keyGroups={keyGroups} onChange={setChordDraft} />
        <Button type="button" size="sm" variant="secondary" onClick={insertChordAsMacro}>
          {t('macro.insertChord', { combo: chordDraft.join(' + ') || t('macro.empty') })}
        </Button>
      </div>

      <div className="flex flex-col gap-1.5">
        {steps.map((step, idx) => (
          <div
            key={idx}
            className="grid grid-cols-[1fr_76px_68px_28px] gap-1.5 items-center bg-[#111317] p-1.5 rounded-lg border border-[#232730]"
          >
            <input
              className={inputClass}
              value={step.key}
              onChange={(e) => updateStep(idx, { key: e.target.value })}
              placeholder={t('macro.keyPlaceholder')}
            />
            <select
              className={inputClass}
              value={step.event}
              onChange={(e) => updateStep(idx, { event: e.target.value as MacroStep['event'] })}
            >
              <option value="tap">tap</option>
              <option value="down">down</option>
              <option value="up">up</option>
            </select>
            <input
              type="number"
              min={0}
              max={5000}
              className={inputClass}
              value={step.delay_ms}
              onChange={(e) => updateStep(idx, { delay_ms: Math.max(0, Number(e.target.value) || 0) })}
              title={t('macro.delayTitle')}
            />
            <button
              type="button"
              onClick={() => onChange(steps.filter((_, i) => i !== idx))}
              className="text-xs text-[#71717A] hover:text-[#EF4444] cursor-pointer"
              title={t('macro.removeStep')}
            >
              ×
            </button>
          </div>
        ))}
      </div>

      <Button
        type="button"
        size="sm"
        variant="secondary"
        onClick={() => onChange([...steps, { key: 'Q', event: 'tap', delay_ms: 35 }])}
      >
        {t('macro.addStep')}
      </Button>
    </div>
  );
}
