import type { ActionConfig } from '../types/studio';

export function defaultActionForKind(kind: string): ActionConfig {
  switch (kind) {
    case 'macro':
      return { kind: 'macro', steps: [{ key: 'H', event: 'tap', delay_ms: 45 }] };
    case 'targeted_shortcut':
      return { kind: 'targeted_shortcut', target_exe: 'Discord.exe', keys: ['Ctrl', 'Shift', 'M'] };
    case 'audio':
      return { kind: 'audio', target: 'mic', operation: 'toggle_mute' };
    case 'audio_output':
      return { kind: 'audio_output', operation: 'cycle', devices: [] };
    case 'media':
      return { kind: 'media', operation: 'play_pause' };
    case 'display':
      return { kind: 'display', mode: 'cycle', modes: [] };
    case 'launch_app':
      return { kind: 'launch_app', target: 'notepad.exe', args: [], focus_if_running: true };
    case 'explorer':
      return { kind: 'explorer', path: 'downloads' };
    case 'radio':
      return { kind: 'radio', target: 'bluetooth', operation: 'toggle' };
    case 'open_url':
      return { kind: 'open_url', url: 'https://github.com' };
    case 'system':
      return { kind: 'system', operation: 'snip' };
    case 'power':
      return { kind: 'power', operation: 'lock' };
    default:
      return { kind: 'shortcut', keys: ['Ctrl', '0'] };
  }
}
