import { Badge } from '../atoms/Badge';
import { inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';
import type { MetricThreshold } from '../types/studio';

interface ThresholdRowProps {
  title: string;
  unit: string;
  min: number;
  max: number;
  currentValue?: number;
  threshold: MetricThreshold;
  onChange: (next: MetricThreshold) => void;
}

export function ThresholdRow({
  title,
  unit,
  min,
  max,
  currentValue,
  threshold,
  onChange,
}: ThresholdRowProps) {
  const { t } = useI18n();
  const tone =
    currentValue === undefined
      ? 'neutral'
      : currentValue >= threshold.danger
        ? 'danger'
        : currentValue >= threshold.warn
          ? 'warn'
          : 'neutral';

  const handleWarn = (raw: number) => {
    const clamped = Math.max(min, Math.min(max, raw));
    onChange({
      warn: clamped,
      danger: Math.max(clamped, threshold.danger),
    });
  };

  const handleDanger = (raw: number) => {
    const clamped = Math.max(min, Math.min(max, raw));
    onChange({
      warn: Math.min(threshold.warn, clamped),
      danger: clamped,
    });
  };

  return (
    <div className="p-4 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-3">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h3 className="text-sm font-semibold text-[#F4F4F5]">{title}</h3>
          <p className="text-[11px] text-[#71717A] font-mono">
            {t('tel.legend', { warn: threshold.warn, danger: threshold.danger, unit })}
          </p>
        </div>
        <Badge tone={tone}>
          {t('tel.live', { val: currentValue !== undefined ? `${Math.round(currentValue)}${unit}` : 'N/A' })}
        </Badge>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between text-[11px] font-mono text-[#FBBF24]">
            <span>{t('tel.warnLabel')}</span>
            <span>{threshold.warn}{unit}</span>
          </div>
          <div className="flex items-center gap-2">
            <input
              type="range"
              min={min}
              max={max}
              value={threshold.warn}
              onChange={(e) => handleWarn(Number(e.target.value))}
              className="flex-1 accent-[#F59E0B]"
            />
            <input
              type="number"
              min={min}
              max={max}
              value={threshold.warn}
              onChange={(e) => handleWarn(Number(e.target.value) || 0)}
              className={`${inputClass} !w-20 text-right font-mono`}
            />
          </div>
        </div>

        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between text-[11px] font-mono text-[#F87171]">
            <span>{t('tel.dangerLabel')}</span>
            <span>{threshold.danger}{unit}</span>
          </div>
          <div className="flex items-center gap-2">
            <input
              type="range"
              min={min}
              max={max}
              value={threshold.danger}
              onChange={(e) => handleDanger(Number(e.target.value))}
              className="flex-1 accent-[#EF4444]"
            />
            <input
              type="number"
              min={min}
              max={max}
              value={threshold.danger}
              onChange={(e) => handleDanger(Number(e.target.value) || 0)}
              className={`${inputClass} !w-20 text-right font-mono`}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
