import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import { MacroStepEditor } from '../molecules/MacroStepEditor';
import { ShortcutRecorder } from '../molecules/ShortcutRecorder';
import type { ActionCatalogEntry, ActionConfig, AudioOutputDevice, KeyGroup } from '../types/studio';
import { AudioActionFields } from './AudioActionFields';
import { SystemActionFields } from './SystemActionFields';

interface ActionPayloadFieldsProps {
  action: ActionConfig;
  catalogEntry?: ActionCatalogEntry;
  keyGroups: KeyGroup[];
  audioOutputs: AudioOutputDevice[];
  onRefreshAudioOutputs: () => void;
  onPickFolder?: () => Promise<string | null>;
  onChange: (next: ActionConfig) => void;
}

const DISPLAY_MODES = [
  { id: 'extend', key: 'payload.displayExtend' as const },
  { id: 'internal', key: 'payload.displayInternal' as const },
  { id: 'external', key: 'payload.displayExternal' as const },
  { id: 'clone', key: 'payload.displayClone' as const },
];

export function ActionPayloadFields({
  action, catalogEntry, keyGroups, audioOutputs, onRefreshAudioOutputs, onPickFolder, onChange,
}: ActionPayloadFieldsProps) {
  const { t } = useI18n();
  switch (action.kind) {
    case 'shortcut':
      return (
        <Field label={t('payload.keyCombo')}>
          <ShortcutRecorder keys={action.keys} keyGroups={keyGroups} onChange={(keys) => onChange({ kind: 'shortcut', keys })} />
        </Field>
      );

    case 'macro':
      return (
        <Field label={t('payload.macroSteps')}>
          <MacroStepEditor steps={action.steps} keyGroups={keyGroups} onChange={(steps) => onChange({ kind: 'macro', steps })} />
        </Field>
      );

    case 'targeted_shortcut':
      return (
        <div className="flex flex-col gap-2.5">
          <Field label={t('payload.targetExe')}>
            <input
              className={inputClass}
              value={action.target_exe}
              onChange={(e) => onChange({ ...action, target_exe: e.target.value })}
              placeholder="Discord.exe"
            />
          </Field>
          <Field label={t('payload.keyCombo')}>
            <ShortcutRecorder keys={action.keys} keyGroups={keyGroups} onChange={(keys) => onChange({ ...action, keys })} />
          </Field>
        </div>
      );

    case 'audio':
    case 'audio_output':
      return (
        <AudioActionFields
          action={action} audioOutputs={audioOutputs}
          onRefreshAudioOutputs={onRefreshAudioOutputs} onChange={onChange}
        />
      );

    case 'media':
      return (
        <Field label={t('payload.mediaCmd')}>
          <select className={inputClass} value={action.operation} onChange={(e) => onChange({ kind: 'media', operation: e.target.value })}>
            {(catalogEntry?.options ?? ['play_pause', 'next', 'prev', 'stop']).map((op) => <option key={op} value={op}>{op}</option>)}
          </select>
        </Field>
      );

    case 'display': {
      const selectedModes = action.modes ?? [];
      const toggleMode = (m: string) => {
        const next = selectedModes.includes(m)
          ? selectedModes.filter((x) => x !== m)
          : [...selectedModes, m];
        onChange({ kind: 'display', mode: action.mode, modes: next });
      };
      return (
        <div className="flex flex-col gap-2.5">
          <Field label={t('payload.displayMode')}>
            <select
              className={inputClass}
              value={action.mode}
              onChange={(e) => onChange({ kind: 'display', mode: e.target.value, modes: selectedModes })}
            >
              {(catalogEntry?.options ?? ['cycle', 'extend', 'internal', 'external', 'clone', 'panel']).map((m) => (
                <option key={m} value={m}>{m}</option>
              ))}
            </select>
          </Field>
          {action.mode === 'cycle' && (
            <Field label={t('payload.displayModesCycle')} hint={selectedModes.length === 0 ? t('payload.displayAll4') : t('payload.displayCount', { count: selectedModes.length })}>
              <div className="flex flex-wrap gap-1.5">
                {DISPLAY_MODES.map((m) => {
                  const active = selectedModes.includes(m.id);
                  return (
                    <button
                      key={m.id}
                      type="button"
                      onClick={() => toggleMode(m.id)}
                      className={`px-2 py-1 rounded border text-[10px] font-mono cursor-pointer ${
                        active
                          ? 'bg-[#FF5A1F]/20 border-[#FF5A1F] text-[#F4F4F5]'
                          : 'bg-[#181B21] border-[#272B34] text-[#A1A1AA] hover:border-[#3A3F4B]'
                      }`}
                    >
                      {t(m.key)}
                    </button>
                  );
                })}
              </div>
            </Field>
          )}
        </div>
      );
    }

    default:
      return (
        <SystemActionFields action={action} catalogEntry={catalogEntry} onPickFolder={onPickFolder} onChange={onChange} />
      );
  }
}
