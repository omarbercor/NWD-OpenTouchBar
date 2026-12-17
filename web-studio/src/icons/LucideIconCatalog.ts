import { CORE_ICONS, type LucideIconEntry } from './catalogCore';
import { EXTENDED_ICONS } from './catalogExtended';

export type { LucideIconEntry };

export const LUCIDE_ICON_CATALOG: LucideIconEntry[] = [
  ...CORE_ICONS,
  ...EXTENDED_ICONS,
];

export const LUCIDE_ICON_MAP: Record<string, LucideIconEntry> = Object.fromEntries(
  LUCIDE_ICON_CATALOG.map((entry) => [entry.key, entry]),
);
