import React, { useMemo, useState } from 'react';
import { Button } from '../atoms/Button';
import { inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { GlobalDefaults, PresetCatalogEntry, Profile } from '../types/studio';
import { validateImportedProfileJson } from '../utils/profileImportValidator';

interface ImportProfileModalProps {
  existingIds: string[];
  existingAssets: string[];
  globalDefaults: GlobalDefaults | null;
  presets: PresetCatalogEntry[];
  onFetchAiPrompt: () => Promise<string>;
  onImport: (profile: Profile, overwrite: boolean) => Promise<void>;
  onClose: () => void;
}

export function ImportProfileModal({
  existingIds,
  existingAssets,
  globalDefaults,
  presets,
  onFetchAiPrompt,
  onImport,
  onClose,
}: ImportProfileModalProps) {
  const { t } = useI18n();
  const [rawJson, setRawJson] = useState('');
  const [overwrite, setOverwrite] = useState(false);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [copiedPrompt, setCopiedPrompt] = useState(false);
  const [downloadingPrompt, setDownloadingPrompt] = useState(false);

  const result = useMemo(
    () => validateImportedProfileJson(rawJson, existingIds, existingAssets, globalDefaults, presets),
    [rawJson, existingIds, existingAssets, globalDefaults, presets],
  );

  const handleFileChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setRawJson(await file.text());
    setSubmitError(null);
  };

  const handleDownloadGuide = async () => {
    setDownloadingPrompt(true);
    setSubmitError(null);
    try {
      const promptText = await onFetchAiPrompt();
      const blob = new Blob([promptText], { type: 'text/markdown;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = 'ai_profilebuilder.md';
      document.body.appendChild(link);
      link.click();
      link.remove();
      URL.revokeObjectURL(url);
    } catch (err) {
      setSubmitError(err instanceof Error ? err.message : t('import.downloadErr'));
    } finally {
      setDownloadingPrompt(false);
    }
  };

  const handleCopyPrompt = async () => {
    try {
      const promptText = await onFetchAiPrompt();
      await navigator.clipboard.writeText(promptText);
      setCopiedPrompt(true);
      window.setTimeout(() => setCopiedPrompt(false), 2200);
    } catch (err) {
      setSubmitError(err instanceof Error ? err.message : t('import.copyErr'));
    }
  };

  const handleSubmit = async () => {
    if (!result.profile || (result.idConflict && !overwrite)) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await onImport(result.profile, result.idConflict && overwrite);
      onClose();
    } catch (err) {
      setSubmitError(err instanceof Error ? err.message : t('import.failed'));
    } finally {
      setBusy(false);
    }
  };

  const canImport = Boolean(result.profile) && (!result.idConflict || overwrite) && !busy;

  return (
    <div className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4" onClick={onClose}>
      <div className="w-full max-w-2xl rounded-2xl bg-[#14171D] border border-[#2B303C] p-4 flex flex-col gap-3 max-h-[88vh]" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-start justify-between gap-2">
          <div>
            <h3 className="text-sm font-semibold text-[#F4F4F5]">{t('import.title')}</h3>
            <p className="text-[11px] font-mono text-[#71717A]">
              {t('import.subtitlePre')} <span className="text-[#D4D4D8]">ai_profilebuilder.md</span> {t('import.subtitlePost')}
            </p>
          </div>
          <button type="button" onClick={onClose} className="text-xs text-[#71717A] hover:text-white px-1.5 cursor-pointer">
            ×
          </button>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-xl bg-[#101318] border border-[#252A35]">
          <span className="text-[11px] font-mono text-[#A1A1AA]">
            {t('import.guideLabel')}
          </span>
          <div className="flex items-center gap-1.5">
            <Button type="button" size="sm" variant="primary" disabled={downloadingPrompt} onClick={() => void handleDownloadGuide()}>
              {downloadingPrompt ? t('import.downloading') : t('import.downloadGuide')}
            </Button>
            <Button type="button" size="sm" variant="secondary" onClick={() => void handleCopyPrompt()}>
              {copiedPrompt ? t('import.copied') : t('import.copyPrompt')}
            </Button>
          </div>
        </div>

        <label className="flex items-center justify-between px-3 py-2 rounded-xl bg-[#0E1014] border border-dashed border-[#2C313D] text-xs font-mono text-[#A1A1AA] cursor-pointer hover:border-[#FF5A1F]">
          <span>{t('import.browseHint')}</span>
          <input type="file" accept=".json,application/json" onChange={(e) => void handleFileChange(e)} className="hidden" />
          <span className="text-[#FF5A1F]">{t('import.browse')}</span>
        </label>

        <textarea
          className={`${inputClass} min-h-44 font-mono text-[11px] leading-relaxed resize-y`}
          value={rawJson}
          onChange={(e) => { setRawJson(e.target.value); setSubmitError(null); }}
          placeholder={t('import.placeholder')}
          spellCheck={false}
        />

        {result.summary && rawJson.trim().length > 0 && (
          <div className="px-3 py-2 rounded-xl bg-[#0F1116] border border-[#232730] text-[11px] font-mono text-[#D4D4D8] flex flex-wrap gap-x-4 gap-y-1">
            <span>{t('import.id')}: <strong>{result.summary.id}</strong></span>
            <span>{t('import.name')}: <strong>{result.summary.name}</strong></span>
            <span>{t('import.grid')}: <strong>{result.summary.rows}×{result.summary.cols}</strong></span>
            <span>{t('import.pages')}: <strong>{result.summary.pages}</strong></span>
            <span>{t('import.items')}: <strong>{result.summary.itemCount}</strong></span>
          </div>
        )}

        {(result.errors.length > 0 || result.warnings.length > 0 || submitError) && (
          <div className="max-h-36 overflow-y-auto flex flex-col gap-1.5 text-[11px] font-mono">
            {submitError && <div className="px-2.5 py-1.5 rounded-lg bg-[#EF4444]/15 border border-[#EF4444]/40 text-[#FCA5A5]">{submitError}</div>}
            {result.errors.map((err, idx) => (
              <div key={idx} className="px-2.5 py-1.5 rounded-lg bg-[#EF4444]/15 border border-[#EF4444]/40 text-[#FCA5A5]">{t('import.errorPrefix')} {err}</div>
            ))}
            {result.warnings.map((w, idx) => (
              <div key={idx} className="px-2.5 py-1.5 rounded-lg bg-[#F59E0B]/15 border border-[#F59E0B]/40 text-[#FCD34D]">{t('import.warnPrefix')} {w}</div>
            ))}
          </div>
        )}

        {result.idConflict && (
          <label className="flex items-center gap-2 text-xs font-mono text-[#FCD34D] cursor-pointer">
            <input type="checkbox" checked={overwrite} onChange={(e) => setOverwrite(e.target.checked)} className="accent-[#FF5A1F]" />
            {t('import.conflict', { id: result.summary?.id ?? '' })}
          </label>
        )}

        <div className="flex items-center justify-end gap-2 pt-1 border-t border-[#222630]">
          <Button type="button" size="sm" variant="ghost" onClick={onClose}>{t('import.cancel')}</Button>
          <Button type="button" size="sm" variant="primary" disabled={!canImport} onClick={() => void handleSubmit()}>
            {busy ? t('import.importing') : result.idConflict && overwrite ? t('import.overwriteSubmit') : t('import.submit')}
          </Button>
        </div>
      </div>
    </div>
  );
}
