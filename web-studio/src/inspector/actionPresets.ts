import type { ActionConfig, DeckItem, PresetCatalogEntry } from '../types/studio';

export interface ActionVisualDefaults {
  label: string;
  iconName: string;
  activeIconName?: string;
}

const NATIVE_ICON_SYSTEM_OPS = new Set(['task_manager', 'open_settings', 'search', 'snip']);

export function supportsNativeAppIcon(action?: ActionConfig): boolean {
  if (!action) return false;
  if (action.kind === 'launch_app' || action.kind === 'explorer') return true;
  return action.kind === 'system' && NATIVE_ICON_SYSTEM_OPS.has(action.operation);
}

export function applyBuiltInPreset(item: DeckItem, preset: PresetCatalogEntry): DeckItem {
  const showLabel = typeof item.icon === 'object' && item.icon ? item.icon.show_label !== false : true;
  return {
    ...item,
    preset: preset.id,
    label: preset.label,
    icon: {
      name: preset.icon_name,
      active_name: preset.active_icon_name ?? undefined,
      show_label: showLabel,
    },
    icon_hash: null,
    action: structuredClone(preset.action),
    feedback: undefined,
  };
}

const SYSTEM_PRESETS: Record<string, ActionVisualDefaults> = {
  snip: { label: 'SNIP', iconName: 'screenshot' },
  task_view: { label: 'TASK VIEW', iconName: 'grid' },
  task_manager: { label: 'TASK MGR', iconName: 'activity' },
  open_settings: { label: 'SETTINGS', iconName: 'settings' },
  lock_workstation: { label: 'LOCK PC', iconName: 'lock' },
  start_menu: { label: 'START', iconName: 'home' },
  search: { label: 'SEARCH', iconName: 'search' },
  clipboard_history: { label: 'CLIPBOARD', iconName: 'clipboard' },
  emoji_picker: { label: 'EMOJI', iconName: 'sparkle' },
  voice_typing: { label: 'VOICE', iconName: 'mic' },
  show_desktop: { label: 'DESKTOP', iconName: 'monitor' },
  desktop_prev: { label: 'DESK PREV', iconName: 'arrow_left' },
  desktop_next: { label: 'DESK NEXT', iconName: 'arrow_right' },
  desktop_new: { label: 'NEW DESK', iconName: 'plus' },
  snap_left: { label: 'SNAP LEFT', iconName: 'arrow_left' },
  snap_right: { label: 'SNAP RIGHT', iconName: 'arrow_right' },
  snap_maximize: { label: 'MAXIMIZE', iconName: 'monitor' },
};

const MEDIA_PRESETS: Record<string, ActionVisualDefaults> = {
  play_pause: { label: 'PLAY / PAUSE', iconName: 'play_pause' },
  next: { label: 'NEXT', iconName: 'next' },
  prev: { label: 'PREV', iconName: 'prev' },
  stop: { label: 'STOP', iconName: 'pause' },
  volume_up: { label: 'VOL +', iconName: 'volume' },
  volume_down: { label: 'VOL -', iconName: 'volume' },
  volume_mute: { label: 'MUTE', iconName: 'volume_off' },
};

const DISPLAY_LABELS: Record<string, string> = {
  panel: 'PROJECT',
  extend: 'EXTEND',
  clone: 'DUPLICATE',
  internal: 'PC ONLY',
  external: '2ND SCREEN',
};

const POWER_PRESETS: Record<string, ActionVisualDefaults> = {
  lock: { label: 'LOCK PC', iconName: 'lock' },
  sleep: { label: 'SLEEP', iconName: 'moon' },
  hibernate: { label: 'HIBERNATE', iconName: 'moon' },
  restart: { label: 'RESTART', iconName: 'refresh' },
  shutdown: { label: 'SHUTDOWN', iconName: 'power' },
};

function exeStem(raw: string): string {
  const leaf = raw.trim().replace(/^.*[/\\]/, '');
  return leaf.replace(/\.exe$/i, '').trim().toUpperCase();
}

export function getActionVisualDefaults(action: ActionConfig): ActionVisualDefaults {
  switch (action.kind) {
    case 'media':
      return MEDIA_PRESETS[action.operation] ?? { label: action.operation.toUpperCase(), iconName: 'play_pause' };
    case 'audio':
      if (action.target === 'mic') return { label: 'MUTE MIC', iconName: 'mic', activeIconName: 'mic_off' };
      if (action.target === 'master') return { label: 'MUTE AUDIO', iconName: 'volume', activeIconName: 'volume_off' };
      return { label: action.target_exe ? `MUTE ${exeStem(action.target_exe)}` : 'MUTE APP', iconName: 'volume_off' };
    case 'audio_output':
      return { label: 'AUDIO OUT', iconName: 'audio_switch' };
    case 'display':
      return { label: DISPLAY_LABELS[action.mode] ?? action.mode.toUpperCase(), iconName: 'project' };
    case 'launch_app':
      return { label: exeStem(action.target) || 'LAUNCH APP', iconName: 'rocket' };
    case 'explorer': {
      const leaf = (action.path ?? '').trim().replace(/^.*[/\\]/, '');
      return { label: leaf ? leaf.toUpperCase().slice(0, 14) : 'EXPLORER', iconName: 'folder' };
    }
    case 'radio':
      return action.target === 'wifi'
        ? { label: 'WI-FI', iconName: 'wifi' }
        : { label: 'BLUETOOTH', iconName: 'bluetooth' };
    case 'open_url': {
      try {
        const host = new URL(action.url).hostname.replace(/^www\./, '').toUpperCase();
        return { label: host.slice(0, 14) || 'OPEN URL', iconName: 'globe' };
      } catch {
        return { label: 'OPEN URL', iconName: 'globe' };
      }
    }
    case 'system':
      return SYSTEM_PRESETS[action.operation] ?? { label: action.operation.toUpperCase(), iconName: 'settings' };
    case 'power':
      return POWER_PRESETS[action.operation] ?? { label: action.operation.toUpperCase(), iconName: 'power' };
    case 'shortcut':
      return { label: action.keys.length > 0 ? action.keys.join('+').toUpperCase().slice(0, 14) : 'SHORTCUT', iconName: 'keyboard' };
    case 'targeted_shortcut':
      return { label: exeStem(action.target_exe) || 'APP SHORTCUT', iconName: 'target' };
    case 'macro':
      return { label: 'MACRO', iconName: 'zap' };
  }
}

export function applyActionWithDefaults(item: DeckItem, nextAction: ActionConfig): DeckItem {
  const showLabel = typeof item.icon === 'object' && item.icon ? item.icon.show_label !== false : true;
  const currentIconName = typeof item.icon === 'object' && item.icon ? (item.icon.name ?? '') : '';
  const currentLabel = (item.label ?? '').trim();
  const nextDefaults = getActionVisualDefaults(nextAction);
  const kindChanged = item.action?.kind !== nextAction.kind;

  if (kindChanged) {
    return {
      ...item,
      preset: undefined,
      label: nextDefaults.label,
      icon: { name: nextDefaults.iconName, active_name: nextDefaults.activeIconName, show_label: showLabel },
      icon_hash: null,
      action: nextAction,
    };
  }

  const prevDefaults = item.action ? getActionVisualDefaults(item.action) : null;
  const labelIsAuto =
    !currentLabel ||
    currentLabel.toUpperCase() === 'NEW ACTION' ||
    (prevDefaults !== null && currentLabel.toUpperCase() === prevDefaults.label.toUpperCase());
  const nextLabel = labelIsAuto && nextDefaults.label !== prevDefaults?.label ? nextDefaults.label : item.label;

  const iconIsAuto =
    !currentIconName ||
    currentIconName === 'sparkle' ||
    (prevDefaults !== null && currentIconName === prevDefaults.iconName);
  const launchTargetChanged =
    item.action?.kind === 'launch_app' && nextAction.kind === 'launch_app' && item.action.target !== nextAction.target;

  let nextIcon = item.icon;
  let nextHash = item.icon_hash;
  if (iconIsAuto && (nextDefaults.iconName !== prevDefaults?.iconName || nextDefaults.activeIconName !== prevDefaults?.activeIconName)) {
    nextIcon = { name: nextDefaults.iconName, active_name: nextDefaults.activeIconName, show_label: showLabel };
    nextHash = null;
  } else if (launchTargetChanged && typeof item.icon === 'object' && item.icon) {
    nextIcon = { name: item.icon.name, active_name: item.icon.active_name, show_label: showLabel };
    nextHash = null;
  }

  return { ...item, label: nextLabel, icon: nextIcon, icon_hash: nextHash, action: nextAction };
}
