import { VectorIcon } from '../icons/VectorIcon';
import type { ActionConfig, DeckItem } from '../types/studio';

interface TileCardProps {
  item: DeckItem;
  accentColor: string;
  cornerShape: string;
  selected: boolean;
  onSelect: () => void;
  onDragStart: () => void;
  onDropOnTile: () => void;
}

export function resolveIconName(item: DeckItem): string {
  if (!item.icon) return '';
  if (typeof item.icon === 'string') return '';
  return item.icon.name ?? '';
}

export function resolveShowLabel(item: DeckItem): boolean {
  if (!item.icon || typeof item.icon === 'string') return true;
  return item.icon.show_label !== false;
}

export function summarizeAction(action?: ActionConfig): string {
  if (!action) return 'UNSET';
  switch (action.kind) {
    case 'shortcut':
      return action.keys.join(' + ') || 'SHORTCUT';
    case 'macro':
      return `MACRO (${action.steps.length})`;
    case 'targeted_shortcut':
      return `${action.target_exe || 'APP'}: ${action.keys.join('+')}`;
    case 'audio':
      return `${action.target.toUpperCase()} ${action.operation.toUpperCase()}`;
    case 'audio_output':
      return `AUDIO ${action.operation.toUpperCase()}`;
    case 'media':
      return action.operation.toUpperCase();
    case 'display':
      return `DISPLAY ${action.mode.toUpperCase()}`;
    case 'launch_app':
      return action.target || 'LAUNCH';
    case 'explorer':
      return action.path ? `DIR ${action.path}` : 'EXPLORER';
    case 'radio':
      return action.target.toUpperCase();
    case 'open_url':
      return 'OPEN URL';
    case 'system':
      return action.operation.toUpperCase();
    case 'power':
      return `POWER ${action.operation.toUpperCase()}`;
  }
}

export function TileCard({
  item,
  accentColor,
  cornerShape,
  selected,
  onSelect,
  onDragStart,
  onDropOnTile,
}: TileCardProps) {
  const iconName = resolveIconName(item);
  const showLabel = resolveShowLabel(item);
  const radiusClass =
    cornerShape === 'sharp' ? 'rounded-md' : cornerShape === 'rounded' ? 'rounded-xl' : 'rounded-2xl';

  return (
    <button
      type="button"
      draggable
      onDragStart={onDragStart}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault();
        onDropOnTile();
      }}
      onClick={onSelect}
      style={{
        borderColor: selected ? accentColor : 'rgba(255,255,255,0.08)',
        boxShadow: selected ? `0 0 0 2px ${accentColor}55` : undefined,
      }}
      className={`group relative flex flex-col items-center justify-center gap-1.5 px-2 py-2.5 bg-[#1C1E22]/85 hover:bg-[#252932]/90 border transition-all cursor-grab active:cursor-grabbing select-none overflow-hidden ${radiusClass}`}
    >
      <VectorIcon name={iconName} className="w-6 h-6 text-[#F4F4F5] shrink-0" />
      {showLabel && (
        <span className="text-[11px] font-mono font-semibold text-[#F4F4F5] leading-tight text-center line-clamp-1">
          {item.label || item.id}
        </span>
      )}
      <span className="text-[9px] font-mono text-[#A1A1AA] truncate max-w-full px-1">
        {summarizeAction(item.action)}
      </span>
    </button>
  );
}
