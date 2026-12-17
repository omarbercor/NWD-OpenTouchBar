import { enCore } from './enCore';
import { enPanels } from './enPanels';

export type StudioLang = 'en' | 'es';
export type TranslationDict = typeof enCore & typeof enPanels;
export type TranslationKey = keyof TranslationDict;
export type TranslationVars = Record<string, string | number>;
