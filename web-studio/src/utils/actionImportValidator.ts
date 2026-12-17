import type { ActionConfig } from '../types/studio';

const AUDIO_OPS = new Set(['toggle_mute', 'mute', 'unmute', 'volume_up', 'volume_down']);
const AUDIO_TARGETS = new Set(['master', 'mic', 'process']);
const AUDIO_OUT_OPS = new Set(['cycle', 'set', 'open_picker']);
const MEDIA_OPS = new Set(['play_pause', 'next', 'prev', 'stop', 'volume_up', 'volume_down', 'volume_mute']);
const DISPLAY_MODES = new Set(['cycle', 'panel', 'extend', 'clone', 'internal', 'external']);
const VALID_CYCLE_MODES = new Set(['extend', 'internal', 'external', 'clone']);
const RADIO_TARGETS = new Set(['wifi', 'bluetooth']);
const RADIO_OPS = new Set(['toggle', 'on', 'off']);
const SYSTEM_OPS = new Set([
  'snip', 'task_view', 'task_manager', 'open_settings', 'lock_workstation',
  'start_menu', 'search', 'clipboard_history', 'emoji_picker', 'voice_typing',
  'show_desktop', 'desktop_prev', 'desktop_next', 'desktop_new',
  'snap_left', 'snap_right', 'snap_maximize',
  'browser_back', 'browser_forward', 'browser_incognito',
]);
const POWER_OPS = new Set(['lock', 'sleep', 'hibernate', 'restart', 'shutdown']);
const MACRO_EVENTS = new Set(['tap', 'down', 'up']);

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}

function asNonEmptyStrings(v: unknown): string[] | null {
  if (!Array.isArray(v) || v.length === 0) return null;
  const out: string[] = [];
  for (const item of v) {
    if (typeof item !== 'string' || !item.trim()) return null;
    out.push(item.trim());
  }
  return out;
}

export function validateActionConfig(raw: unknown, ctx: string): { action?: ActionConfig; error?: string } {
  if (!isRecord(raw) || typeof raw.kind !== 'string') {
    return { error: `${ctx}: missing action.kind` };
  }
  const kind = raw.kind;
  switch (kind) {
    case 'command':
      return { error: `${ctx}: action.kind "command" is blocked in Studio imports for security` };

    case 'shortcut': {
      const keys = asNonEmptyStrings(raw.keys);
      return keys ? { action: { kind, keys } } : { error: `${ctx}: shortcut requires non-empty "keys" array` };
    }

    case 'targeted_shortcut': {
      const keys = asNonEmptyStrings(raw.keys);
      if (typeof raw.target_exe !== 'string' || !raw.target_exe.trim()) {
        return { error: `${ctx}: targeted_shortcut requires "target_exe"` };
      }
      return keys
        ? { action: { kind, target_exe: raw.target_exe.trim(), keys } }
        : { error: `${ctx}: targeted_shortcut requires non-empty "keys"` };
    }

    case 'macro': {
      if (!Array.isArray(raw.steps) || raw.steps.length === 0) {
        return { error: `${ctx}: macro requires non-empty "steps" array` };
      }
      const steps = [];
      for (let i = 0; i < raw.steps.length; i += 1) {
        const s = raw.steps[i];
        if (!isRecord(s) || typeof s.key !== 'string' || !s.key.trim()) {
          return { error: `${ctx}: macro.steps[${i}] missing "key"` };
        }
        const event = typeof s.event === 'string' && MACRO_EVENTS.has(s.event) ? s.event : null;
        if (!event) return { error: `${ctx}: macro.steps[${i}] invalid event (use tap, down, or up)` };
        const delay = typeof s.delay_ms === 'number' && s.delay_ms >= 0 ? Math.round(s.delay_ms) : 0;
        steps.push({ key: s.key.trim(), event: event as 'tap' | 'down' | 'up', delay_ms: delay });
      }
      return { action: { kind, steps } };
    }

    case 'audio': {
      if (typeof raw.target !== 'string' || !AUDIO_TARGETS.has(raw.target)) {
        return { error: `${ctx}: audio.target must be master, mic, or process` };
      }
      if (typeof raw.operation !== 'string' || !AUDIO_OPS.has(raw.operation)) {
        return { error: `${ctx}: audio.operation is invalid` };
      }
      const exe = typeof raw.target_exe === 'string' && raw.target_exe.trim() ? raw.target_exe.trim() : undefined;
      if (raw.target === 'process' && !exe) {
        return { error: `${ctx}: audio with target "process" requires "target_exe"` };
      }
      return { action: { kind, target: raw.target, target_exe: exe, operation: raw.operation } };
    }

    case 'audio_output': {
      if (typeof raw.operation !== 'string' || !AUDIO_OUT_OPS.has(raw.operation)) {
        return { error: `${ctx}: audio_output.operation must be cycle, set, or open_picker` };
      }
      const devices = Array.isArray(raw.devices)
        ? raw.devices.filter((d): d is string => typeof d === 'string' && d.trim().length > 0)
        : [];
      const device = typeof raw.device === 'string' && raw.device.trim() ? raw.device.trim() : undefined;
      return { action: { kind, operation: raw.operation, devices, device } };
    }

    case 'media':
      return typeof raw.operation === 'string' && MEDIA_OPS.has(raw.operation)
        ? { action: { kind, operation: raw.operation } }
        : { error: `${ctx}: media.operation is invalid` };

    case 'display': {
      if (typeof raw.mode !== 'string' || !DISPLAY_MODES.has(raw.mode)) {
        return { error: `${ctx}: display.mode must be cycle, extend, internal, external, clone, or panel` };
      }
      const modes = Array.isArray(raw.modes)
        ? raw.modes.filter((m): m is string => typeof m === 'string' && VALID_CYCLE_MODES.has(m.trim().toLowerCase())).map((m) => m.trim().toLowerCase())
        : undefined;
      return { action: { kind, mode: raw.mode, ...(modes && modes.length > 0 ? { modes } : {}) } };
    }

    case 'launch_app':
      if (typeof raw.target !== 'string' || !raw.target.trim()) {
        return { error: `${ctx}: launch_app requires non-empty "target"` };
      }
      return {
        action: {
          kind,
          target: raw.target.trim(),
          args: Array.isArray(raw.args) ? raw.args.filter((a): a is string => typeof a === 'string') : [],
          focus_if_running: raw.focus_if_running !== false,
        },
      };

    case 'explorer':
      return {
        action: { kind, path: typeof raw.path === 'string' && raw.path.trim() ? raw.path.trim() : undefined },
      };

    case 'open_url': {
      const url = typeof raw.url === 'string' ? raw.url.trim() : '';
      if (!/^https?:\/\//i.test(url)) {
        return { error: `${ctx}: open_url requires an http:// or https:// URL` };
      }
      return { action: { kind, url } };
    }

    case 'radio':
      if (typeof raw.target !== 'string' || !RADIO_TARGETS.has(raw.target)) {
        return { error: `${ctx}: radio.target must be wifi or bluetooth` };
      }
      const op = typeof raw.operation === 'string' ? raw.operation : 'toggle';
      return RADIO_OPS.has(op)
        ? { action: { kind, target: raw.target, operation: op } }
        : { error: `${ctx}: radio.operation must be toggle, on, or off` };

    case 'system':
      if (typeof raw.operation !== 'string' || !SYSTEM_OPS.has(raw.operation)) {
        return { error: `${ctx}: system.operation "${String(raw.operation)}" is not supported` };
      }
      return {
        action: { kind, operation: raw.operation, page: typeof raw.page === 'string' ? raw.page.trim() || undefined : undefined },
      };

    case 'power':
      return typeof raw.operation === 'string' && POWER_OPS.has(raw.operation)
        ? { action: { kind, operation: raw.operation } }
        : { error: `${ctx}: power.operation must be lock, sleep, hibernate, restart, or shutdown` };

    default:
      return { error: `${ctx}: unsupported action.kind "${kind}"` };
  }
}
