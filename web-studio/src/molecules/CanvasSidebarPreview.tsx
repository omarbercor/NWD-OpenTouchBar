import { useI18n } from '../i18n/I18nContext';
import { VectorIcon } from '../icons/VectorIcon';
import { resolveIconName } from '../molecules/TileCard';
import type { DeckItem } from '../types/studio';

interface CanvasSidebarPreviewProps {
  items: DeckItem[];
  accentColor: string;
  inheritGlobalSidebar: boolean;
  selectedSidebarId: string | null;
  onSelectSidebarItem: (id: string) => void;
  onCustomizeSidebarForApp: () => void;
}

export function CanvasSidebarPreview({
  items,
  accentColor,
  inheritGlobalSidebar,
  selectedSidebarId,
  onSelectSidebarItem,
  onCustomizeSidebarForApp,
}: CanvasSidebarPreviewProps) {
  const { t } = useI18n();
  return (
    <div className="w-20 flex flex-col gap-2 shrink-0">
      {items.map((s) => {
        const isSelected = selectedSidebarId === s.id;
        return (
          <button
            key={s.id}
            type="button"
            onClick={() => {
              if (inheritGlobalSidebar) onCustomizeSidebarForApp();
              else onSelectSidebarItem(s.id);
            }}
            style={{
              borderColor: isSelected ? accentColor : 'rgba(255,255,255,0.1)',
              boxShadow: isSelected ? `0 0 0 2px ${accentColor}55` : undefined,
            }}
            title={
              inheritGlobalSidebar
                ? t('canvas.sidebarGlobalTip')
                : t('canvas.sidebarEditTip', { label: s.label || s.id })
            }
            className={`rounded-xl bg-[#1C1E22]/85 hover:bg-[#252932]/90 border flex flex-col items-center justify-center px-1 text-[10px] font-mono text-[#A1A1AA] cursor-pointer transition-colors ${
              s.type === 'slider' ? 'flex-[2.4]' : 'flex-1'
            }`}
          >
            {s.type === 'slider' ? (
              <div className="w-3 h-14 rounded-full bg-[#111317] overflow-hidden flex items-end p-0.5">
                <div className="w-full h-3/5 rounded-full" style={{ backgroundColor: accentColor }} />
              </div>
            ) : (
              <VectorIcon name={resolveIconName(s)} className="w-4 h-4 text-[#E4E4E7]" />
            )}
          </button>
        );
      })}
    </div>
  );
}
