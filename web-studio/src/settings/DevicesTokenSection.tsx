import { useState } from 'react';
import { Badge } from '../atoms/Badge';
import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import type { ConnectedDevice, TabletCommandResult } from '../types/studio';

interface DevicesTokenSectionProps {
  devices: ConnectedDevice[];
  token: string;
  onConnectTablet: () => Promise<TabletCommandResult>;
  onInstallTabletApk: () => Promise<TabletCommandResult>;
}

export function DevicesTokenSection({
  devices,
  token,
  onConnectTablet,
  onInstallTabletApk,
}: DevicesTokenSectionProps) {
  const { t } = useI18n();
  const [busyAction, setBusyAction] = useState<'connect' | 'install' | null>(null);
  const [result, setResult] = useState<TabletCommandResult | null>(null);

  const runTabletCmd = async (kind: 'connect' | 'install') => {
    setBusyAction(kind);
    setResult(null);
    try {
      const res = kind === 'connect' ? await onConnectTablet() : await onInstallTabletApk();
      setResult(res);
    } catch (err) {
      setResult({
        ok: false,
        status: 'error',
        message: err instanceof Error ? err.message : t('dev.commError'),
      });
    } finally {
      setBusyAction(null);
    }
  };

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div className="p-4 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-3">
        <div className="flex items-center justify-between gap-2">
          <h3 className="text-sm font-semibold">{t('dev.connectedTablets', { count: devices.length })}</h3>
          <div className="flex items-center gap-1.5">
            <Button type="button" size="sm" variant="primary" disabled={busyAction !== null} onClick={() => void runTabletCmd('connect')}>
              {busyAction === 'connect' ? t('dev.starting') : t('dev.startTablet')}
            </Button>
            <Button type="button" size="sm" variant="secondary" disabled={busyAction !== null} onClick={() => void runTabletCmd('install')}>
              {busyAction === 'install' ? t('dev.installing') : t('dev.installApk')}
            </Button>
          </div>
        </div>

        {result && (
          <div className={`px-3 py-2 rounded-xl border text-xs font-mono ${
            result.ok
              ? 'bg-[#22C55E]/10 border-[#22C55E]/35 text-[#86EFAC]'
              : 'bg-[#F59E0B]/10 border-[#F59E0B]/35 text-[#FCD34D]'
          }`}>
            {result.message}
          </div>
        )}

        {devices.length === 0 ? (
          <p className="text-xs text-[#71717A] font-mono">
            {t('dev.emptyHint')}
          </p>
        ) : (
          devices.map((d) => (
            <div
              key={d.device_id}
              className="p-2.5 rounded-xl bg-[#111317] border border-[#232730] flex items-center justify-between text-xs font-mono"
            >
              <div>
                <div className="text-[#F4F4F5] font-semibold">{d.device_model}</div>
                <div className="text-[11px] text-[#71717A]">
                  {d.screen} · SDK {d.android_sdk}
                </div>
              </div>
              <Badge tone="neutral">{t('dev.connected')}</Badge>
            </div>
          ))
        )}
      </div>

      <div className="p-4 rounded-2xl bg-[#16181D] border border-[#262A33] flex flex-col gap-2">
        <h3 className="text-sm font-semibold">{t('dev.tokenTitle')}</h3>
        <p className="text-xs text-[#71717A]">
          {t('dev.tokenDesc')}
        </p>
        <div className="flex items-center gap-2">
          <code className="flex-1 px-2.5 py-1.5 rounded-lg bg-[#111317] border border-[#232730] text-[11px] font-mono text-[#A1A1AA] truncate">
            {token}
          </code>
          <Button
            type="button"
            size="sm"
            variant="secondary"
            onClick={() => navigator.clipboard?.writeText(token)}
          >
            {t('dev.copy')}
          </Button>
        </div>
      </div>
    </div>
  );
}
