import React from 'react';

interface BadgeProps {
  tone?: 'neutral' | 'warn' | 'danger' | 'accent';
  children: React.ReactNode;
  className?: string;
}

export function Badge({ tone = 'neutral', children, className = '' }: BadgeProps) {
  const styles: Record<NonNullable<BadgeProps['tone']>, string> = {
    neutral: 'bg-[#1C1F26] text-[#A1A1AA] border-[#2A2E37]',
    warn: 'bg-[#F59E0B]/15 text-[#FBBF24] border-[#F59E0B]/40',
    danger: 'bg-[#EF4444]/15 text-[#F87171] border-[#EF4444]/40',
    accent: 'bg-[#FF5A1F]/15 text-[#FF8A5B] border-[#FF5A1F]/40',
  };

  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2 py-0.5 rounded-md border text-[11px] font-mono ${styles[tone]} ${className}`}
    >
      {children}
    </span>
  );
}
