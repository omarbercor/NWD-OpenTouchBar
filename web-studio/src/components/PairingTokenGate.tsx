import { useState } from 'react';
import { Button } from '../atoms/Button';
import { Field, inputClass } from '../atoms/Field';
import { useI18n } from '../i18n/I18nContext';

interface PairingTokenGateProps {
  onConnect: (token: string) => void;
}

export function PairingTokenGate({ onConnect }: PairingTokenGateProps) {
  const { t } = useI18n();
  const [manualToken, setManualToken] = useState('');

  return (
    <div className="h-screen w-screen bg-[#0E1013] text-[#F4F4F5] flex items-center justify-center p-6">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          onConnect(manualToken);
        }}
        className="w-full max-w-md p-6 rounded-2xl bg-[#16181D] border border-[#2A2E37] flex flex-col gap-3"
      >
        <h1 className="text-base font-semibold">NWD: OpenTouchBar Studio</h1>
        <p className="text-xs text-[#A1A1AA]">
          {t('gate.descPre')} <code className="font-mono">http://127.0.0.1:9120</code> {t('gate.descPost')}
        </p>
        <Field label={t('gate.tokenLabel')}>
          <input
            className={inputClass}
            value={manualToken}
            onChange={(e) => setManualToken(e.target.value)}
            placeholder={t('gate.tokenPlaceholder')}
            required
          />
        </Field>
        <Button type="submit" variant="primary">
          {t('gate.connect')}
        </Button>
      </form>
    </div>
  );
}
