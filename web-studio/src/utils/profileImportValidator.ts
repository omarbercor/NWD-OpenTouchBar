import type { BackgroundMode, GlobalDefaults, PresetCatalogEntry, Profile, ThemeConfig } from '../types/studio';
import { validateImportItems } from './itemImportValidator';

export interface ImportSummary {
  id: string;
  name: string;
  rows: number;
  cols: number;
  pages: number;
  itemCount: number;
}

export interface ImportValidationResult {
  profile: Profile | null;
  errors: string[];
  warnings: string[];
  idConflict: boolean;
  summary?: ImportSummary;
}

const BG_MODES = new Set<BackgroundMode>(['desktop_wallpaper', 'solid', 'image']);
const CORNER_SHAPES = new Set(['squircle', 'rounded', 'sharp']);
const ID_RE = /^[a-zA-Z0-9_-]{1,64}$/;

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}

function stripJsonFences(raw: string): string {
  const trimmed = raw.trim();
  const match = /^```(?:json)?\s*\r?\n([\s\S]*?)\r?\n```$/i.exec(trimmed);
  return match ? match[1].trim() : trimmed;
}

export function validateImportedProfileJson(
  rawText: string,
  existingIds: string[],
  existingAssets: string[],
  globalDefaults: GlobalDefaults | null,
  presets: PresetCatalogEntry[] = [],
): ImportValidationResult {
  const errors: string[] = [];
  const warnings: string[] = [];
  const cleanText = stripJsonFences(rawText);
  if (!cleanText) return { profile: null, errors: ['Paste JSON or select a .json file to validate.'], warnings, idConflict: false };

  let parsed: unknown;
  try { parsed = JSON.parse(cleanText); } catch (err) {
    return { profile: null, errors: [`Invalid JSON: ${err instanceof Error ? err.message : 'parse error'}`], warnings, idConflict: false };
  }
  if (!isRecord(parsed)) return { profile: null, errors: ['Root JSON value must be an object.'], warnings, idConflict: false };

  const id = typeof parsed.id === 'string' ? parsed.id.trim() : '';
  if (!ID_RE.test(id)) errors.push('Profile "id" must be 1..64 ASCII letters, digits, "_" or "-".');
  if (id === 'default') errors.push('Profile "id" cannot be "default" (reserved system fallback).');

  const name = typeof parsed.name === 'string' ? parsed.name.trim() : '';
  if (!name) errors.push('Profile "name" must be a non-empty string.');

  const gridObj = isRecord(parsed.grid) ? parsed.grid : {};
  const rows = typeof gridObj.rows === 'number' && Number.isInteger(gridObj.rows) ? gridObj.rows : 2;
  const cols = typeof gridObj.cols === 'number' && Number.isInteger(gridObj.cols) ? gridObj.cols : 4;
  const gapPx = typeof gridObj.gap_px === 'number' ? Math.max(4, Math.min(24, Math.round(gridObj.gap_px))) : 12;
  if (rows < 1 || rows > 6 || cols < 1 || cols > 8) errors.push(`Grid ${rows}x${cols} out of range (rows 1..6, cols 1..8).`);

  const themeObj = isRecord(parsed.theme) ? parsed.theme : {};
  const bgMode = typeof themeObj.background_mode === 'string' ? themeObj.background_mode : (globalDefaults?.background_mode ?? 'desktop_wallpaper');
  if (!BG_MODES.has(bgMode as BackgroundMode)) errors.push(`theme.background_mode "${bgMode}" must be desktop_wallpaper, solid, or image.`);

  const cornerShape = typeof themeObj.corner_shape === 'string' ? themeObj.corner_shape : (globalDefaults?.corner_shape ?? 'squircle');
  if (!CORNER_SHAPES.has(cornerShape)) errors.push(`theme.corner_shape "${cornerShape}" must be squircle, rounded, or sharp.`);

  const rawOpacity = typeof themeObj.overlay_opacity === 'number' ? themeObj.overlay_opacity : (globalDefaults?.overlay_opacity ?? 0.55);
  const overlayOpacity = Math.max(0, Math.min(0.95, rawOpacity));
  const bgAsset = typeof themeObj.background_asset === 'string' && themeObj.background_asset.trim() ? themeObj.background_asset.trim() : null;
  if (bgMode === 'image' && !bgAsset) {
    warnings.push('background_mode is "image" with no background_asset: upload an image in Profile tab after importing.');
  } else if (bgMode === 'image' && bgAsset && !existingAssets.includes(bgAsset)) {
    warnings.push(`Asset "${bgAsset}" is not uploaded yet: upload it in Profile tab -> Background Image.`);
  }

  const targetExes = Array.isArray(parsed.target_exes)
    ? parsed.target_exes.filter((x): x is string => typeof x === 'string' && x.trim().length > 0).map((x) => x.trim())
    : [];
  const targetExe = typeof parsed.target_exe === 'string' && parsed.target_exe.trim() ? parsed.target_exe.trim() : targetExes[0] ?? null;
  if (targetExes.length === 0 && !targetExe) warnings.push('No target_exes defined: you can bind the .exe in the Profile tab later.');

  const items = validateImportItems(parsed.items ?? [], 'grid', rows, cols, presets, errors, warnings);
  const inheritSidebar = parsed.inherit_global_sidebar !== false;
  const sidebar = isRecord(parsed.sidebar)
    ? { visible: parsed.sidebar.visible !== false, items: validateImportItems(parsed.sidebar.items ?? [], 'sidebar', rows, 1, presets, errors, warnings) }
    : null;

  const rawAccent = typeof themeObj.accent_color === 'string' ? themeObj.accent_color.trim() : '';
  const inheritGlobalAccent =
    themeObj.inherit_global_accent === true ||
    rawAccent === '' ||
    ['global', 'default'].includes(rawAccent.toLowerCase());

  const theme: ThemeConfig = {
    background_mode: (BG_MODES.has(bgMode as BackgroundMode) ? bgMode : 'desktop_wallpaper') as BackgroundMode,
    background_color: typeof themeObj.background_color === 'string' ? themeObj.background_color : (globalDefaults?.background_color ?? '#111214'),
    background_asset: bgMode === 'desktop_wallpaper' ? 'desktop_wallpaper.jpg' : bgAsset,
    background_hash: null,
    overlay_opacity: overlayOpacity,
    inherit_global_accent: inheritGlobalAccent,
    accent_color: inheritGlobalAccent ? (globalDefaults?.accent_color ?? '#FF5A1F') : rawAccent,
    corner_shape: cornerShape,
    font_style: themeObj.font_style === 'sans' ? 'sans' : 'monospace',
  };

  const pages = items.reduce((m, it) => Math.max(m, (it.page ?? 0) + 1), 1);
  const idConflict = id.length > 0 && existingIds.includes(id);
  const profile: Profile | null = errors.length === 0
    ? {
        schema_version: 1, id, name, target_exe: targetExe,
        target_exes: targetExes.length > 0 ? targetExes : targetExe ? [targetExe] : [],
        grid: { rows, cols, gap_px: gapPx }, inherit_global_sidebar: inheritSidebar,
        sidebar, idle_mode: { renderer: 'braun_clock', after_seconds: 300 }, theme, items,
      }
    : null;

  return { profile, errors, warnings, idConflict, summary: { id: id || '(missing)', name: name || '(missing)', rows, cols, pages, itemCount: items.length } };
}
