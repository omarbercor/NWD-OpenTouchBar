import { useState } from 'react';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import { VectorIcon } from '../icons/VectorIcon';
import { ItemInspector } from '../inspector/ItemInspector';
import { resolveIconName } from '../molecules/TileCard';
import type {
  ActionCatalogResponse,
  AudioOutputDevice,
  DeckItem,
  GlobalDefaults,
} from '../types/studio';

interface GlobalSidebarEditorProps {
  globals: GlobalDefaults;
  catalog: ActionCatalogResponse | null;
  audioOutputs: AudioOutputDevice[];
  onRefreshAudioOutputs: () => void;
  onUploadNamedAsset: (filename: string, data: Blob) => Promise<string>;
  onPickFolder: () => Promise<string | null>;
  onChange: (next: GlobalDefaults) => void;
}

export function GlobalSidebarEditor({
  globals,
  catalog,
  audioOutputs,
  onRefreshAudioOutputs,
  onUploadNamedAsset,
  onPickFolder,
  onChange,
}: GlobalSidebarEditorProps) {
  const { t } = useI18n();
  const items = globals.default_sidebar.items;
  const [selectedId, setSelectedId] = useState<string | null>(items[0]?.id ?? null);

  const selectedItem = items.find((i) => i.id === selectedId) ?? null;

  const updateItems = (nextItems: DeckItem[]) => {
    const normalized = nextItems.map((it, idx) => ({ ...it, row: idx, col: 0 }));
    onChange({
      ...globals,
      default_sidebar: { ...globals.default_sidebar, items: normalized },
    });
  };

  const addSlot = () => {
    const id = `btn_gside_${Date.now().toString(36).slice(-4)}`;
    const nextItem: DeckItem = {
      id,
      row: items.length,
      col: 0,
      row_span: 1,
      col_span: 1,
      type: 'button',
      label: 'NEW ACTION',
      icon: { name: 'sparkle', show_label: false },
      action: { kind: 'shortcut', keys: ['Ctrl', '0'] },
    };
    updateItems([...items, nextItem]);
    setSelectedId(id);
  };

  const moveSlot = (idx: number, dir: -1 | 1) => {
    const target = idx + dir;
    if (target < 0 || target >= items.length) return;
    const copy = items.slice();
    [copy[idx], copy[target]] = [copy[target], copy[idx]];
    updateItems(copy);
  };

  return (
    <div className="grid grid-cols-1 md:grid-cols-[260px_1fr] gap-4">
      <div className="p-4 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-3">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-semibold">{t('gside.title')}</h3>
          <Button type="button" size="sm" variant="secondary" onClick={addSlot}>
            {t('gside.add')}
          </Button>
        </div>

        <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
          <input
            type="checkbox"
            checked={globals.default_sidebar.visible}
            onChange={(e) =>
              onChange({
                ...globals,
                default_sidebar: { ...globals.default_sidebar, visible: e.target.checked },
              })
            }
            className="accent-[#FF5A1F]"
          />
          {t('gside.showDefault')}
        </label>

        <div className="flex flex-col gap-1.5">
          {items.map((slot, idx) => {
            const active = slot.id === selectedId;
            return (
              <div
                key={slot.id}
                onClick={() => setSelectedId(slot.id)}
                className={`flex items-center justify-between gap-2 px-2.5 py-2 rounded-xl border cursor-pointer ${
                  active
                    ? 'bg-[#1E2128] border-[#FF5A1F]'
                    : 'bg-[#111317] border-[#232730] hover:border-[#3A3F4B]'
                }`}
              >
                <div className="flex items-center gap-2 min-w-0">
                  {slot.type === 'slider' ? (
                    <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[#272B34] text-[#F4F4F5]">
                      VOL
                    </span>
                  ) : (
                    <VectorIcon name={resolveIconName(slot)} className="w-4 h-4 text-[#E4E4E7] shrink-0" />
                  )}
                  <span className="text-xs font-mono truncate">{slot.label || slot.id}</span>
                </div>
                <div className="flex items-center gap-1 shrink-0 text-[11px] text-[#71717A]">
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      moveSlot(idx, -1);
                    }}
                    className="hover:text-white px-1 cursor-pointer"
                  >
                    ↑
                  </button>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      moveSlot(idx, 1);
                    }}
                    className="hover:text-white px-1 cursor-pointer"
                  >
                    ↓
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="rounded-2xl bg-[#16181D] border border-[#262A33] overflow-hidden">
        <ItemInspector
          item={selectedItem}
          zone="sidebar"
          catalog={catalog}
          audioOutputs={audioOutputs}
          onRefreshAudioOutputs={onRefreshAudioOutputs}
          onUploadNamedAsset={onUploadNamedAsset}
          onPickFolder={onPickFolder}
          onChange={(updated) => updateItems(items.map((i) => (i.id === updated.id ? updated : i)))}
          onDelete={(id) => {
            updateItems(items.filter((i) => i.id !== id));
            if (selectedId === id) setSelectedId(null);
          }}
        />
      </div>
    </div>
  );
}
