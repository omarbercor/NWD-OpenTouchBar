import { LUCIDE_ICON_CATALOG } from '../icons/LucideIconCatalog';
import type { ActionConfig, DeckItem, PresetCatalogEntry } from '../types/studio';
import { validateActionConfig } from './actionImportValidator';

const VALID_ICON_KEYS = new Set(LUCIDE_ICON_CATALOG.map((e) => e.key));

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}

function shouldWarnHiddenSubtitle(action?: ActionConfig): boolean {
  if (!action) return false;
  if (action.kind === 'audio_output' || action.kind === 'radio') return true;
  return action.kind === 'display' && action.mode === 'panel';
}

export function validateImportItems(
  list: unknown,
  zone: 'grid' | 'sidebar',
  rows: number,
  cols: number,
  presets: PresetCatalogEntry[],
  errors: string[],
  warnings: string[],
): DeckItem[] {
  if (!Array.isArray(list)) {
    errors.push(`${zone}: items must be an array`);
    return [];
  }
  const seenIds = new Set<string>();
  const seenSlots = new Set<string>();
  const out: DeckItem[] = [];

  for (let i = 0; i < list.length; i += 1) {
    const raw = list[i];
    const ctx = `${zone}.items[${i}]`;
    if (!isRecord(raw)) { errors.push(`${ctx}: must be an object`); continue; }

    const id = typeof raw.id === 'string' ? raw.id.trim() : '';
    if (!id) errors.push(`${ctx}: missing non-empty "id"`);
    else if (seenIds.has(id)) errors.push(`${ctx}: duplicate item id "${id}"`);
    seenIds.add(id);

    const itemType = raw.type === 'slider' || raw.type === 'telemetry' ? raw.type : raw.type === 'button' ? 'button' : null;
    if (!itemType) { errors.push(`${ctx}: invalid type (use button, slider, or telemetry)`); continue; }

    const page = typeof raw.page === 'number' && Number.isInteger(raw.page) && raw.page >= 0 ? raw.page : 0;
    const row = typeof raw.row === 'number' && Number.isInteger(raw.row) ? raw.row : -1;
    const col = typeof raw.col === 'number' && Number.isInteger(raw.col) ? raw.col : -1;
    if (zone === 'grid' && (row < 0 || row >= rows || col < 0 || col >= cols)) {
      errors.push(`${ctx} ("${id || i}"): row=${row}, col=${col} outside ${rows}x${cols} grid`);
    }
    if (zone === 'grid') {
      const slotKey = `${page}:${row}:${col}`;
      if (seenSlots.has(slotKey)) errors.push(`${ctx}: overlapping slot (page ${page}, row ${row}, col ${col})`);
      seenSlots.add(slotKey);
    }

    const presetId = typeof raw.preset === 'string' && raw.preset.trim() ? raw.preset.trim() : undefined;
    const matchedPreset = presetId ? presets.find((p) => p.id === presetId) : undefined;
    if (presetId && presets.length > 0 && !matchedPreset) {
      errors.push(`${ctx} ("${id || i}"): unknown built-in preset "${presetId}"`);
    }

    let action: ActionConfig | undefined;
    if (itemType === 'button') {
      if (matchedPreset) {
        action = structuredClone(matchedPreset.action);
      } else {
        const res = validateActionConfig(raw.action, `${ctx} ("${id || i}")`);
        if (res.error) errors.push(res.error);
        action = res.action;
      }
    }

    let label = typeof raw.label === 'string' && raw.label.trim() ? raw.label : undefined;
    if (!label && matchedPreset) label = matchedPreset.label;

    let icon = raw.icon as DeckItem['icon'];
    if (isRecord(raw.icon) && typeof raw.icon.name === 'string' && raw.icon.name.trim()) {
      if (!VALID_ICON_KEYS.has(raw.icon.name.trim())) {
        warnings.push(`${ctx}: unknown Lucide icon "${raw.icon.name}", tablet may render empty`);
      }
    } else if (typeof raw.icon !== 'string' && raw.icon != null) {
      icon = undefined;
    }
    if (!icon && matchedPreset) {
      icon = { name: matchedPreset.icon_name, active_name: matchedPreset.active_icon_name ?? undefined, show_label: true };
    }

    const feedback = isRecord(raw.feedback) ? (raw.feedback as DeckItem['feedback']) : undefined;
    if (feedback?.show_subtitle === false && shouldWarnHiddenSubtitle(action)) {
      warnings.push(`${ctx} ("${id || i}"): show_subtitle: false hides live status text (e.g. active audio device); omit feedback for Auto.`);
    }

    out.push({
      id: id || `${zone}_${i}`,
      preset: matchedPreset ? matchedPreset.id : presetId,
      page: zone === 'grid' ? page : 0,
      row: Math.max(0, row),
      col: zone === 'sidebar' ? 0 : Math.max(0, col),
      row_span: typeof raw.row_span === 'number' && raw.row_span >= 1 ? raw.row_span : 1,
      col_span: typeof raw.col_span === 'number' && raw.col_span >= 1 ? raw.col_span : 1,
      type: itemType,
      label,
      icon,
      action,
      feedback,
      control: typeof raw.control === 'string' ? raw.control : undefined,
      min: typeof raw.min === 'number' ? raw.min : undefined,
      max: typeof raw.max === 'number' ? raw.max : undefined,
    });
  }
  return out;
}
