import { useEffect, useState } from 'react';
import { useI18n } from '../i18n/I18nContext';
import type { DeckItem, GlobalDefaults, Profile } from '../types/studio';
import { computePageCount, getItemPage, removePageFromItems } from '../utils/pageHelpers';

interface UseProfileDraftParams {
  profiles: Profile[];
  globalDefaults: GlobalDefaults | null;
  saveProfile: (profile: Profile) => Promise<Profile>;
  createProfile: (profile: Profile) => Promise<Profile>;
  deleteProfile: (id: string) => Promise<void>;
}

export function useProfileDraft({
  profiles, globalDefaults, saveProfile, createProfile, deleteProfile,
}: UseProfileDraftParams) {
  const { t } = useI18n();
  const [inspectorTab, setInspectorTab] = useState<'button' | 'profile'>('button');
  const [selectedId, setSelectedId] = useState<string>('default');
  const [draft, setDraft] = useState<Profile | null>(null);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [selectedTarget, setSelectedTarget] = useState<{ zone: 'grid' | 'sidebar'; id: string } | null>(null);
  const [activePage, setActivePage] = useState(0);
  const [minPages, setMinPages] = useState(1);

  useEffect(() => {
    if (profiles.length === 0) return;
    const target = profiles.find((p) => p.id === selectedId) ?? profiles[0];
    setSelectedId(target.id);
    const switchedProfile = draft?.id !== target.id;
    if (!dirty || switchedProfile) {
      setDraft(structuredClone(target));
      setDirty(false);
      if (switchedProfile) {
        setSelectedTarget(target.items[0] ? { zone: 'grid', id: target.items[0].id } : null);
        setActivePage(0);
        setMinPages(1);
      }
    }
  }, [profiles, selectedId]);

  const selectProfile = (id: string) => {
    const found = profiles.find((p) => p.id === id);
    if (!found) return;
    setSelectedId(id);
    setDraft(structuredClone(found));
    setSelectedTarget(found.items[0] ? { zone: 'grid', id: found.items[0].id } : null);
    setActivePage(0);
    setMinPages(1);
    setDirty(false);
    setNotice(null);
  };

  const updateDraft = (next: Profile) => { setDraft(next); setDirty(true); setNotice(null); };

  const handleSaveProfile = async () => {
    if (!draft) return;
    setSaving(true);
    setNotice(null);
    try {
      await saveProfile(draft);
      setDirty(false);
      setNotice(t('draft.syncedNotice'));
    } catch (err) {
      setNotice(err instanceof Error ? err.message : t('draft.saveFailed'));
    } finally { setSaving(false); }
  };

  const handleCreateProfile = async (prof: Profile) => {
    const created = await createProfile(prof);
    setSelectedId(created.id);
    setDraft(structuredClone(created));
    setActivePage(0);
    setMinPages(1);
    setDirty(false);
  };

  const handleImportProfile = async (prof: Profile, overwrite: boolean) => {
    const saved = overwrite ? await saveProfile(prof) : await createProfile(prof);
    setSelectedId(saved.id);
    setDraft(structuredClone(saved));
    setSelectedTarget(saved.items[0] ? { zone: 'grid', id: saved.items[0].id } : null);
    setActivePage(0);
    setMinPages(1);
    setDirty(false);
    setNotice(t('draft.importedNotice'));
  };

  const handleDeleteProfile = async (id: string) => {
    await deleteProfile(id);
    if (selectedId === id) selectProfile('default');
  };

  const pageCount = computePageCount(draft?.items ?? [], minPages);
  const safePage = Math.max(0, Math.min(activePage, pageCount - 1));

  const handleAddPage = () => {
    const nextIdx = pageCount;
    setMinPages(pageCount + 1);
    setActivePage(nextIdx);
    setSelectedTarget(null);
  };

  const handleDeletePage = (pageIndex: number) => {
    if (!draft || pageCount <= 1) return;
    const nextItems = removePageFromItems(draft.items, pageIndex);
    const nextMin = Math.max(1, pageCount - 1);
    setMinPages(nextMin);
    setActivePage(Math.max(0, Math.min(safePage, nextMin - 1)));
    setSelectedTarget(null);
    updateDraft({ ...draft, items: nextItems });
  };

  const handleAddAtSlot = (row: number, col: number) => {
    if (!draft) return;
    const id = `btn_${safePage}_${row}_${col}_${Date.now().toString(36).slice(-4)}`;
    const newItem: DeckItem = {
      id, page: safePage, row, col, row_span: 1, col_span: 1, type: 'button', label: 'NEW ACTION',
      icon: { name: 'sparkle', show_label: true }, action: { kind: 'shortcut', keys: ['Ctrl', '0'] },
    };
    updateDraft({ ...draft, items: [...draft.items, newItem] });
    setSelectedTarget({ zone: 'grid', id });
    setInspectorTab('button');
  };

  const handleSwapPositions = (sourceId: string, targetRow: number, targetCol: number) => {
    if (!draft) return;
    const source = draft.items.find((i) => i.id === sourceId);
    if (!source) return;
    const sourcePage = getItemPage(source);
    const occupant = draft.items.find(
      (i) => getItemPage(i) === sourcePage && i.row === targetRow && i.col === targetCol,
    );
    const items = draft.items.map((item) => {
      if (item.id === sourceId) return { ...item, row: targetRow, col: targetCol };
      if (occupant && item.id === occupant.id) return { ...item, row: source.row, col: source.col };
      return item;
    });
    updateDraft({ ...draft, items });
  };

  const handleCustomizeSidebarForApp = () => {
    if (!draft) return;
    const seeded = structuredClone(globalDefaults?.default_sidebar ?? draft.sidebar ?? { visible: true, items: [] });
    updateDraft({ ...draft, inherit_global_sidebar: false, sidebar: seeded });
    if (seeded.items[0]) { setSelectedTarget({ zone: 'sidebar', id: seeded.items[0].id }); setInspectorTab('button'); }
  };

  const handleUpdateItem = (updated: DeckItem) => {
    if (!draft) return;
    if (selectedTarget?.zone === 'sidebar' && draft.sidebar) {
      updateDraft({ ...draft, sidebar: { ...draft.sidebar, items: draft.sidebar.items.map((i) => (i.id === updated.id ? updated : i)) } });
    } else {
      updateDraft({ ...draft, items: draft.items.map((i) => (i.id === updated.id ? updated : i)) });
    }
  };

  const handleDeleteItem = (id: string) => {
    if (!draft) return;
    if (selectedTarget?.zone === 'sidebar' && draft.sidebar) {
      updateDraft({ ...draft, sidebar: { ...draft.sidebar, items: draft.sidebar.items.filter((i) => i.id !== id).map((it, idx) => ({ ...it, row: idx })) } });
    } else {
      updateDraft({ ...draft, items: draft.items.filter((i) => i.id !== id) });
    }
    setSelectedTarget(null);
  };

  const effectiveSidebar = draft
    ? draft.inherit_global_sidebar ? globalDefaults?.default_sidebar ?? draft.sidebar : draft.sidebar
    : null;
  const selectedItem = draft && selectedTarget
    ? (selectedTarget.zone === 'sidebar' ? draft.sidebar?.items : draft.items)?.find((i) => i.id === selectedTarget.id) ?? null
    : null;

  return {
    inspectorTab, setInspectorTab, selectedId, draft, dirty, saving, notice, selectedTarget, setSelectedTarget,
    activePage: safePage, pageCount, setActivePage, handleAddPage, handleDeletePage,
    effectiveSidebar, selectedItem, selectProfile, updateDraft, handleSaveProfile, handleCreateProfile,
    handleImportProfile, handleDeleteProfile, handleAddAtSlot, handleSwapPositions, handleCustomizeSidebarForApp,
    handleUpdateItem, handleDeleteItem,
  };
}
