import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import { resolveIconName, resolveShowLabel } from '../molecules/TileCard';
import type { ActionCatalogResponse, AudioOutputDevice, DeckItem, ItemFeedbackConfig } from '../types/studio';
import { ActionPayloadFields } from './ActionPayloadFields';
import { applyActionWithDefaults } from './actionPresets';
import { defaultActionForKind } from './defaultActions';
import { LucideIconPicker } from './LucideIconPicker';
import { PresetSelector } from './PresetSelector';

interface ItemInspectorProps {
  item: DeckItem | null;
  zone: 'grid' | 'sidebar';
  catalog: ActionCatalogResponse | null;
  audioOutputs: AudioOutputDevice[];
  onRefreshAudioOutputs: () => void;
  onUploadNamedAsset: (filename: string, data: Blob) => Promise<string>;
  onPickFolder: () => Promise<string | null>;
  onChange: (next: DeckItem) => void;
  onDelete: (id: string) => void;
}

export function ItemInspector({
  item,
  zone,
  catalog,
  audioOutputs,
  onRefreshAudioOutputs,
  onUploadNamedAsset,
  onPickFolder,
  onChange,
  onDelete,
}: ItemInspectorProps) {
  const { t } = useI18n();
  if (!item) {
    return (
      <div className="p-4 text-xs text-[#71717A] font-mono">
        {t('item.empty')}
      </div>
    );
  }

  const iconName = resolveIconName(item);
  const showLabel = resolveShowLabel(item);
  const currentKind = item.action?.kind ?? 'shortcut';
  const catalogEntry = catalog?.actions.find((a) => a.kind === currentKind);

  const toggleShowLabel = (nextShow: boolean) => {
    const prevObj = typeof item.icon === 'object' && item.icon ? item.icon : {};
    onChange({ ...item, icon: { ...prevObj, name: iconName || 'sparkle', show_label: nextShow } });
  };

  const updateFeedback = (patch: Partial<ItemFeedbackConfig>) => {
    onChange({ ...item, feedback: { ...(item.feedback ?? {}), ...patch } });
  };

  const handleSidebarTypeChange = (nextType: DeckItem['type']) => {
    if (nextType === 'slider') {
      onChange({ ...item, type: 'slider', label: 'VOL', control: 'master_volume', min: 0, max: 100, action: undefined });
    } else {
      onChange({
        ...item,
        type: 'button',
        label: item.label || 'ACTION',
        icon: item.icon ?? { name: 'sparkle', show_label: false },
        action: item.action ?? { kind: 'shortcut', keys: ['Ctrl', '0'] },
        control: undefined,
      });
    }
  };

  return (
    <div className="p-4 flex flex-col gap-3.5">
      <div className="flex items-center justify-between">
        <span className="text-[11px] font-mono uppercase tracking-wider text-[#A1A1AA]">
          {zone === 'sidebar' ? t('item.sidebarSlot', { num: item.row + 1 }) : t('item.gridButton', { r: item.row, c: item.col })}
        </span>
        <Button type="button" size="sm" variant="danger" onClick={() => onDelete(item.id)}>
          {t('item.remove')}
        </Button>
      </div>

      {zone === 'sidebar' && (
        <Field label={t('item.sidebarType')}>
          <select className={inputClass} value={item.type} onChange={(e) => handleSidebarTypeChange(e.target.value as DeckItem['type'])}>
            <option value="button">{t('item.sidebarTypeButton')}</option>
            <option value="slider">{t('item.sidebarTypeSlider')}</option>
          </select>
        </Field>
      )}

      {item.type !== 'slider' && (
        <PresetSelector item={item} presets={catalog?.presets ?? []} onChange={onChange} />
      )}

      <Field label={t('item.label')}>
        <input className={inputClass} value={item.label ?? ''} onChange={(e) => onChange({ ...item, label: e.target.value })} />
      </Field>

      {item.type !== 'slider' && (
        <>
          <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
            <input type="checkbox" checked={showLabel} onChange={(e) => toggleShowLabel(e.target.checked)} className="accent-[#FF5A1F]" />
            {t('item.showLabel')}
          </label>

          <LucideIconPicker
            iconName={iconName}
            showLabel={showLabel}
            onUploadNamedAsset={onUploadNamedAsset}
            onSelectIcon={(icon) => onChange({ ...item, icon })}
          />

          <Field label={t('item.actionType')} hint={catalogEntry?.category}>
            <select
              className={inputClass}
              value={currentKind}
              onChange={(e) => onChange(applyActionWithDefaults(item, defaultActionForKind(e.target.value)))}
            >
              {(catalog?.actions ?? []).map((a) => (
                <option key={a.kind} value={a.kind}>{a.label} ({a.kind})</option>
              ))}
            </select>
          </Field>

          {item.action && (
            <ActionPayloadFields
              action={item.action}
              catalogEntry={catalogEntry}
              keyGroups={catalog?.key_groups ?? []}
              audioOutputs={audioOutputs}
              onRefreshAudioOutputs={onRefreshAudioOutputs}
              onPickFolder={onPickFolder}
              onChange={(nextAction) => onChange(applyActionWithDefaults(item, nextAction))}
            />
          )}

          <div className="grid grid-cols-2 gap-2 pt-1 border-t border-[#222630]">
            <Field label={t('item.highlight')}>
              <select
                className={inputClass}
                value={item.feedback?.active_state ?? ''}
                onChange={(e) => updateFeedback({ active_state: (e.target.value || undefined) as ItemFeedbackConfig['active_state'] })}
              >
                <option value="">{t('item.highlightAuto')}</option>
                <option value="none">{t('item.highlightNone')}</option>
                <option value="subtle">{t('item.highlightSubtle')}</option>
                <option value="accent">{t('item.highlightAccent')}</option>
                <option value="danger">{t('item.highlightDanger')}</option>
              </select>
            </Field>
            <Field label={t('item.liveSubtitle')}>
              <select
                className={inputClass}
                value={item.feedback?.show_subtitle === undefined ? '' : String(item.feedback.show_subtitle)}
                onChange={(e) => updateFeedback({ show_subtitle: e.target.value === '' ? undefined : e.target.value === 'true' })}
              >
                <option value="">{t('item.subtitleAuto')}</option>
                <option value="true">{t('item.subtitleShow')}</option>
                <option value="false">{t('item.subtitleHide')}</option>
              </select>
            </Field>
          </div>
        </>
      )}
    </div>
  );
}
