import { VectorIcon } from '../icons/VectorIcon';
import type { TelemetrySnapshot } from '../types/studio';
import { PageDotsPreview } from './PagePagerBar';

interface CanvasBottomPreviewProps {
  profileName: string;
  telemetry: TelemetrySnapshot;
  activePage: number;
  pageCount: number;
  accentColor: string;
  onSelectPage: (page: number) => void;
}

export function CanvasBottomPreview({
  profileName,
  telemetry,
  activePage,
  pageCount,
  accentColor,
  onSelectPage,
}: CanvasBottomPreviewProps) {
  const cpu = telemetry.metrics.cpu_percent;
  const ram = telemetry.metrics.ram_percent;
  const gpu = telemetry.metrics.gpu_temp_c;
  const levels = telemetry.levels ?? {};
  const colorFor = (lvl?: string) =>
    lvl === 'danger' ? 'text-[#EF4444] font-bold' : lvl === 'warn' ? 'text-[#F59E0B]' : 'text-[#A1A1AA]';

  return (
    <div className="relative z-10 flex items-center gap-3 px-3 py-1.5 rounded-xl bg-[#15171B]/80 text-[11px] font-mono tabular-nums">
      <PageDotsPreview
        activePage={activePage}
        pageCount={pageCount}
        accentColor={accentColor}
        onSelectPage={onSelectPage}
      />
      <span className="flex-1 min-w-0 truncate text-[#A1A1AA]/80 text-[10px]">{profileName}</span>
      <div className="flex items-center gap-3 shrink-0">
        <span className={`inline-block w-[8ch] ${colorFor(levels.cpu_percent)}`}>
          {`CPU ${cpu !== undefined ? Math.round(cpu) : '--'}%`}
        </span>
        <span className={`inline-block w-[8ch] ${colorFor(levels.ram_percent)}`}>
          {`RAM ${ram !== undefined ? Math.round(ram) : '--'}%`}
        </span>
        <span className={`inline-block w-[9ch] ${colorFor(levels.gpu_temp_c)}`}>
          {`GPU ${gpu !== undefined ? Math.round(gpu) : '--'}°C`}
        </span>
      </div>
      <div className="flex items-center gap-2 shrink-0 text-[#71717A]">
        <VectorIcon name="mouse" className="w-3.5 h-3.5" />
        <VectorIcon name="keyboard" className="w-3.5 h-3.5" />
        <VectorIcon name="settings" className="w-3.5 h-3.5" />
        <VectorIcon name="link" className="w-3.5 h-3.5 text-[#52525B]" />
        <span className="text-[#F4F4F5] font-bold pl-1">12:00</span>
      </div>
    </div>
  );
}
