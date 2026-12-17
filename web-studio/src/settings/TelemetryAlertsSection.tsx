import { Badge } from '../atoms/Badge';
import { useI18n } from '../i18n/I18nContext';
import { ThresholdRow } from '../molecules/ThresholdRow';
import type { TelemetrySnapshot, TelemetryThresholds } from '../types/studio';

interface TelemetryAlertsSectionProps {
  telemetry: TelemetrySnapshot;
  telDraft: TelemetryThresholds;
  onChange: (next: TelemetryThresholds) => void;
}

function toneFor(level?: string): 'neutral' | 'warn' | 'danger' {
  if (level === 'danger') return 'danger';
  if (level === 'warn') return 'warn';
  return 'neutral';
}

export function TelemetryAlertsSection({
  telemetry,
  telDraft,
  onChange,
}: TelemetryAlertsSectionProps) {
  const { t } = useI18n();
  const m = telemetry.metrics;
  const lv = telemetry.levels ?? {};

  const cards = [
    { label: 'CPU', val: m.cpu_percent, unit: '%', lvl: lv.cpu_percent },
    { label: 'RAM', val: m.ram_percent, unit: '%', lvl: lv.ram_percent },
    { label: t('tel.ramGb'), val: m.ram_used_gb, unit: ' GB', lvl: undefined },
    { label: t('tel.gpuTemp'), val: m.gpu_temp_c, unit: '°C', lvl: lv.gpu_temp_c },
    { label: t('tel.gpuUtil'), val: m.gpu_percent, unit: '%', lvl: lv.gpu_percent },
  ];

  return (
    <div className="flex flex-col gap-4">
      <div className="grid grid-cols-2 sm:grid-cols-5 gap-3">
        {cards.map((card) => (
          <div
            key={card.label}
            className="p-3.5 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-1.5"
          >
            <span className="text-[11px] font-mono text-[#71717A] uppercase">{card.label}</span>
            <div className="flex items-center justify-between">
              <span className="text-lg font-mono font-semibold text-[#F4F4F5]">
                {card.val !== undefined ? `${card.val}${card.unit}` : 'N/A'}
              </span>
              <Badge tone={toneFor(card.lvl)}>{card.lvl ?? t('tel.normal')}</Badge>
            </div>
          </div>
        ))}
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <ThresholdRow
          title={t('tel.gpuTemp')}
          unit="°C"
          min={35}
          max={105}
          currentValue={m.gpu_temp_c}
          threshold={telDraft.gpu_temp_c}
          onChange={(gpu_temp_c) => onChange({ ...telDraft, gpu_temp_c })}
        />
        <ThresholdRow
          title={t('tel.cpuUsage')}
          unit="%"
          min={10}
          max={100}
          currentValue={m.cpu_percent}
          threshold={telDraft.cpu_percent}
          onChange={(cpu_percent) => onChange({ ...telDraft, cpu_percent })}
        />
        <ThresholdRow
          title={t('tel.ramUsage')}
          unit="%"
          min={10}
          max={100}
          currentValue={m.ram_percent}
          threshold={telDraft.ram_percent}
          onChange={(ram_percent) => onChange({ ...telDraft, ram_percent })}
        />
        <ThresholdRow
          title={t('tel.gpuUtil')}
          unit="%"
          min={10}
          max={100}
          currentValue={m.gpu_percent}
          threshold={telDraft.gpu_percent}
          onChange={(gpu_percent) => onChange({ ...telDraft, gpu_percent })}
        />
      </div>
    </div>
  );
}
