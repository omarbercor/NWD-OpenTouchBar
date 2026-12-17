import { useState } from 'react';
import { useI18n } from '../i18n/I18nContext';
import { VectorIcon } from '../icons/VectorIcon';
import { CanvasBottomPreview } from '../molecules/CanvasBottomPreview';
import { CanvasSidebarPreview } from '../molecules/CanvasSidebarPreview';
import { PagePagerBar } from '../molecules/PagePagerBar';
import { TileCard } from '../molecules/TileCard';
import type { DeckItem, GlobalDefaults, Profile, SidebarConfig, TelemetrySnapshot } from '../types/studio';
import { getItemPage } from '../utils/pageHelpers';
import { resolveEffectiveAccent } from '../utils/themeHelpers';

interface DeckCanvasProps {
  profile: Profile;
  globalDefaults: GlobalDefaults | null;
  activePage: number;
  pageCount: number;
  effectiveSidebar: SidebarConfig | null;
  selectedTarget: { zone: 'grid' | 'sidebar'; id: string } | null;
  telemetry: TelemetrySnapshot;
  onSelectPage: (page: number) => void;
  onAddPage: () => void;
  onDeletePage: (page: number) => void;
  onSelectGridItem: (itemId: string) => void;
  onSelectSidebarItem: (itemId: string) => void;
  onCustomizeSidebarForApp: () => void;
  onAddAtSlot: (row: number, col: number) => void;
  onSwapPositions: (sourceId: string, targetRow: number, targetCol: number) => void;
}

export function DeckCanvas({
  profile,
  globalDefaults,
  activePage,
  pageCount,
  effectiveSidebar,
  selectedTarget,
  telemetry,
  onSelectPage,
  onAddPage,
  onDeletePage,
  onSelectGridItem,
  onSelectSidebarItem,
  onCustomizeSidebarForApp,
  onAddAtSlot,
  onSwapPositions,
}: DeckCanvasProps) {
  const { t } = useI18n();
  const [draggedId, setDraggedId] = useState<string | null>(null);
  const rows = profile.grid.rows;
  const cols = profile.grid.cols;

  const findAt = (r: number, c: number): DeckItem | undefined =>
    profile.items.find((i) => getItemPage(i) === activePage && i.row === r && i.col === c);

  const sidebarVisible = effectiveSidebar?.visible !== false;
  const sidebarItems = effectiveSidebar?.items ?? [];
  const effectiveAccent = resolveEffectiveAccent(profile.theme, globalDefaults);

  return (
    <div className="flex-1 flex flex-col items-center justify-center p-4 overflow-auto">
      <PagePagerBar
        activePage={activePage}
        pageCount={pageCount}
        onSelectPage={onSelectPage}
        onAddPage={onAddPage}
        onDeletePage={onDeletePage}
      />

      <div className="w-full max-w-4xl rounded-[28px] p-3 bg-[#090A0C] border-2 border-[#252932] shadow-2xl">
        <div
          className="relative rounded-2xl overflow-hidden p-3 flex flex-col gap-2.5 min-h-[380px]"
          style={{ backgroundColor: profile.theme.background_color || '#111214' }}
        >
          <div
            className="absolute inset-0 pointer-events-none"
            style={{
              background:
                profile.theme.background_mode === 'solid'
                  ? 'none'
                  : `radial-gradient(circle at 20% 20%, ${effectiveAccent}22, transparent 55%)`,
            }}
          />

          <div className="relative z-10 flex items-center justify-between px-3 py-1.5 rounded-xl bg-[#15171B]/80 text-[11px] font-mono text-[#A1A1AA]">
            <span>{t('canvas.topTabsPreview')}</span>
            <span className="px-2 py-0.5 rounded-md text-white text-[10px]" style={{ backgroundColor: effectiveAccent }}>
              {profile.name}
            </span>
          </div>

          <div className="relative z-10 flex-1 flex gap-3 min-h-[260px]">
            <div
              className="flex-1 grid gap-2.5 min-w-0"
              style={{
                gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
                gridTemplateRows: `repeat(${rows}, minmax(0, 1fr))`,
              }}
            >
              {Array.from({ length: rows }).map((_, r) =>
                Array.from({ length: cols }).map((__, c) => {
                  const item = findAt(r, c);
                  if (item) {
                    return (
                      <TileCard
                        key={item.id}
                        item={item}
                        accentColor={effectiveAccent}
                        cornerShape={profile.theme.corner_shape}
                        selected={selectedTarget?.zone === 'grid' && selectedTarget.id === item.id}
                        onSelect={() => onSelectGridItem(item.id)}
                        onDragStart={() => setDraggedId(item.id)}
                        onDropOnTile={() => {
                          if (draggedId && draggedId !== item.id) {
                            onSwapPositions(draggedId, r, c);
                          }
                          setDraggedId(null);
                        }}
                      />
                    );
                  }
                  return (
                    <button
                      key={`empty-${activePage}-${r}-${c}`}
                      type="button"
                      onDragOver={(e) => e.preventDefault()}
                      onDrop={(e) => {
                        e.preventDefault();
                        if (draggedId) {
                          onSwapPositions(draggedId, r, c);
                          setDraggedId(null);
                        }
                      }}
                      onClick={() => onAddAtSlot(r, c)}
                      className="rounded-2xl border border-dashed border-[#2C313C] hover:border-[#FF5A1F]/70 bg-[#15171B]/45 flex flex-col items-center justify-center gap-1 text-[#52525B] hover:text-[#FF5A1F] transition-colors cursor-pointer"
                    >
                      <VectorIcon name="plus" className="w-5 h-5" />
                      <span className="text-[10px] font-mono">{t('canvas.addSlot', { r, c })}</span>
                    </button>
                  );
                }),
              )}
            </div>

            {sidebarVisible && (
              <CanvasSidebarPreview
                items={sidebarItems}
                accentColor={effectiveAccent}
                inheritGlobalSidebar={profile.inherit_global_sidebar}
                selectedSidebarId={selectedTarget?.zone === 'sidebar' ? selectedTarget.id : null}
                onSelectSidebarItem={onSelectSidebarItem}
                onCustomizeSidebarForApp={onCustomizeSidebarForApp}
              />
            )}
          </div>

          <CanvasBottomPreview
            profileName={profile.name}
            telemetry={telemetry}
            activePage={activePage}
            pageCount={pageCount}
            accentColor={effectiveAccent}
            onSelectPage={onSelectPage}
          />
        </div>
      </div>

      <p className="mt-2.5 text-[11px] text-[#71717A] font-mono">
        {profile.inherit_global_sidebar ? t('canvas.footerGlobal') : t('canvas.footerCustom')}
      </p>
    </div>
  );
}
