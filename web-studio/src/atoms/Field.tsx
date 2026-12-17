import React from 'react';

interface FieldProps {
  label: string;
  hint?: string;
  children: React.ReactNode;
}

export function Field({ label, hint, children }: FieldProps) {
  return (
    <label className="flex flex-col gap-1.5 text-xs">
      <span className="flex items-center justify-between text-[11px] uppercase tracking-wider text-[#A1A1AA] font-mono">
        <span>{label}</span>
        {hint && <span className="normal-case text-[10px] text-[#71717A]">{hint}</span>}
      </span>
      {children}
    </label>
  );
}

export const inputClass =
  'w-full bg-[#111317] border border-[#2A2E37] rounded-lg px-2.5 py-1.5 text-xs text-[#F4F4F5] placeholder:text-[#52525B] focus:outline-none focus:border-[#FF5A1F]';
