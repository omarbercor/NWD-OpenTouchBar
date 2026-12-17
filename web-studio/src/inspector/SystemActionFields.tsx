import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { ActionCatalogEntry, ActionConfig } from '../types/studio';

type SystemAction = Extract<
  ActionConfig,
  { kind: 'launch_app' | 'explorer' | 'radio' | 'open_url' | 'system' | 'power' }
>;

interface SystemActionFieldsProps {
  action: SystemAction;
  catalogEntry?: ActionCatalogEntry;
  onPickFolder?: () => Promise<string | null>;
  onChange: (next: ActionConfig) => void;
}

const FOLDER_ALIASES = ['downloads', 'documents', 'desktop', 'pictures', 'music', 'videos'];
const SYSTEM_OPS = ['snip', 'task_view', 'task_manager', 'open_settings'];
const POWER_OPS = ['lock', 'sleep', 'hibernate', 'restart', 'shutdown'];

export function SystemActionFields({ action, catalogEntry, onPickFolder, onChange }: SystemActionFieldsProps) {
  const { t } = useI18n();
  switch (action.kind) {
    case 'launch_app':
      return (
        <div className="flex flex-col gap-2.5">
          <Field label={t('sys.exeOrPath')}>
            <input className={inputClass} value={action.target} onChange={(e) => onChange({ ...action, target: e.target.value })} placeholder="notepad.exe" />
          </Field>
          <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
            <input
              type="checkbox" checked={action.focus_if_running} className="accent-[#FF5A1F]"
              onChange={(e) => onChange({ ...action, focus_if_running: e.target.checked })}
            />
            {t('sys.focusIfRunning')}
          </label>
        </div>
      );

    case 'explorer':
      return (
        <div className="flex flex-col gap-2">
          <Field label={t('sys.folderLabel')} hint={t('sys.folderHint')}>
            <div className="flex gap-1.5">
              <input
                className={inputClass} value={action.path ?? ''} placeholder={t('sys.folderPlaceholder')}
                onChange={(e) => onChange({ kind: 'explorer', path: e.target.value.trim() || undefined })}
              />
              {onPickFolder && (
                <Button
                  type="button" size="sm" variant="secondary"
                  onClick={async () => { const picked = await onPickFolder(); if (picked) onChange({ kind: 'explorer', path: picked }); }}
                >
                  {t('sys.browse')}
                </Button>
              )}
            </div>
          </Field>
          <div className="flex flex-wrap gap-1">
            {FOLDER_ALIASES.map((alias) => (
              <button
                key={alias} type="button" onClick={() => onChange({ kind: 'explorer', path: alias })}
                className={`px-1.5 py-0.5 rounded border text-[10px] font-mono cursor-pointer ${
                  action.path === alias
                    ? 'bg-[#FF5A1F]/20 border-[#FF5A1F] text-[#F4F4F5]'
                    : 'bg-[#181B21] border-[#272B34] text-[#A1A1AA] hover:border-[#3A3F4B]'
                }`}
              >
                {alias}
              </button>
            ))}
          </div>
        </div>
      );

    case 'radio':
      return (
        <div className="grid grid-cols-2 gap-2">
          <Field label={t('sys.radio')}>
            <select className={inputClass} value={action.target} onChange={(e) => onChange({ ...action, target: e.target.value })}>
              <option value="wifi">Wi-Fi</option>
              <option value="bluetooth">Bluetooth</option>
            </select>
          </Field>
          <Field label={t('sys.radioOp')}>
            <select className={inputClass} value={action.operation} onChange={(e) => onChange({ ...action, operation: e.target.value })}>
              <option value="toggle">toggle</option>
              <option value="on">on</option>
              <option value="off">off</option>
            </select>
          </Field>
        </div>
      );

    case 'open_url':
      return (
        <Field label={t('sys.url')}>
          <input className={inputClass} value={action.url} onChange={(e) => onChange({ kind: 'open_url', url: e.target.value })} placeholder="https://github.com" />
        </Field>
      );

    case 'system':
      return (
        <div className="flex flex-col gap-2.5">
          <Field label={t('sys.winOp')}>
            <select className={inputClass} value={action.operation} onChange={(e) => onChange({ ...action, operation: e.target.value })}>
              {(catalogEntry?.options ?? SYSTEM_OPS).map((op) => <option key={op} value={op}>{op}</option>)}
            </select>
          </Field>
          {action.operation === 'open_settings' && (
            <Field label={t('sys.settingsPage')} hint={t('sys.settingsHint')}>
              <input className={inputClass} value={action.page ?? ''} onChange={(e) => onChange({ ...action, page: e.target.value.trim() || undefined })} placeholder="sound" />
            </Field>
          )}
        </div>
      );

    case 'power':
      return (
        <Field label={t('sys.powerOp')}>
          <select className={inputClass} value={action.operation} onChange={(e) => onChange({ kind: 'power', operation: e.target.value })}>
            {(catalogEntry?.options ?? POWER_OPS).map((op) => <option key={op} value={op}>{op}</option>)}
          </select>
        </Field>
      );
  }
}
