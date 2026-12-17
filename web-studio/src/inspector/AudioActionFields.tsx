import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { ActionConfig, AudioOutputDevice } from '../types/studio';

interface AudioActionFieldsProps {
  action: Extract<ActionConfig, { kind: 'audio' | 'audio_output' }>;
  audioOutputs: AudioOutputDevice[];
  onRefreshAudioOutputs: () => void;
  onChange: (next: ActionConfig) => void;
}

export function AudioActionFields({
  action,
  audioOutputs,
  onRefreshAudioOutputs,
  onChange,
}: AudioActionFieldsProps) {
  const { t } = useI18n();
  if (action.kind === 'audio') {
    return (
      <div className="flex flex-col gap-2.5">
        <Field label={t('audio.target')}>
          <select
            className={inputClass}
            value={action.target}
            onChange={(e) => onChange({ ...action, target: e.target.value })}
          >
            <option value="master">{t('audio.master')}</option>
            <option value="mic">{t('audio.mic')}</option>
            <option value="process">{t('audio.process')}</option>
          </select>
        </Field>
        {action.target === 'process' && (
          <Field label={t('payload.targetExe')}>
            <input
              className={inputClass}
              value={action.target_exe ?? ''}
              onChange={(e) => onChange({ ...action, target_exe: e.target.value })}
              placeholder="Zoom.exe"
            />
          </Field>
        )}
        <Field label={t('audio.operation')}>
          <select
            className={inputClass}
            value={action.operation}
            onChange={(e) => onChange({ ...action, operation: e.target.value })}
          >
            <option value="toggle_mute">{t('audio.toggleMute')}</option>
            <option value="mute">{t('audio.mute')}</option>
            <option value="unmute">{t('audio.unmute')}</option>
          </select>
        </Field>
      </div>
    );
  }

  const toggleDevice = (name: string) => {
    const exists = action.devices.includes(name);
    const devices = exists ? action.devices.filter((d) => d !== name) : [...action.devices, name];
    onChange({ ...action, devices });
  };

  return (
    <div className="flex flex-col gap-2.5">
      <Field label={t('audio.operation')}>
        <select
          className={inputClass}
          value={action.operation}
          onChange={(e) => onChange({ ...action, operation: e.target.value })}
        >
          <option value="cycle">{t('audio.outCycle')}</option>
          <option value="set">{t('audio.outSet')}</option>
          <option value="open_picker">{t('audio.outPicker')}</option>
        </select>
      </Field>
      {action.operation === 'set' && (
        <Field label={t('audio.deviceName')}>
          <select
            className={inputClass}
            value={action.device ?? ''}
            onChange={(e) => onChange({ ...action, device: e.target.value })}
          >
            <option value="">{t('audio.chooseDevice')}</option>
            {audioOutputs.map((d) => (
              <option key={d.id} value={d.name}>
                {d.name}
              </option>
            ))}
          </select>
        </Field>
      )}
      {action.operation === 'cycle' && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between text-[11px] font-mono text-[#A1A1AA]">
            <span>{t('audio.cycleSubset')}</span>
            <Button type="button" size="sm" variant="ghost" onClick={onRefreshAudioOutputs}>
              {t('audio.refresh')}
            </Button>
          </div>
          <div className="flex flex-col gap-1 max-h-32 overflow-y-auto">
            {audioOutputs.map((d) => (
              <label
                key={d.id}
                className="flex items-center gap-2 px-2 py-1.5 rounded-lg bg-[#111317] border border-[#232730] text-[11px] cursor-pointer"
              >
                <input
                  type="checkbox"
                  checked={action.devices.includes(d.name)}
                  onChange={() => toggleDevice(d.name)}
                  className="accent-[#FF5A1F]"
                />
                <span className="truncate">{d.name}</span>
              </label>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
