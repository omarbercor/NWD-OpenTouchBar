import type { GlobalDefaults, ThemeConfig } from '../types/studio';

export function isGlobalAccent(theme: Pick<ThemeConfig, 'inherit_global_accent' | 'accent_color'>): boolean {
  if (theme.inherit_global_accent) return true;
  const normalized = (theme.accent_color || '').trim().toLowerCase();
  return normalized === '' || normalized === 'global' || normalized === 'default';
}

export function resolveEffectiveAccent(
  theme: Pick<ThemeConfig, 'inherit_global_accent' | 'accent_color'>,
  globalDefaults: GlobalDefaults | null,
): string {
  const globalHex = globalDefaults?.accent_color || '#FF5A1F';
  return isGlobalAccent(theme) ? globalHex : theme.accent_color;
}
