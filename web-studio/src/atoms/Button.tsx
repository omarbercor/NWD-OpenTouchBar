import React from 'react';

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  size?: 'sm' | 'md';
}

export function Button({
  variant = 'secondary',
  size = 'md',
  className = '',
  children,
  ...rest
}: ButtonProps) {
  const base =
    'inline-flex items-center justify-center gap-1.5 font-medium rounded-xl transition-colors cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed';
  const sizes = size === 'sm' ? 'px-2.5 py-1.5 text-xs' : 'px-3.5 py-2 text-xs';
  const variants: Record<NonNullable<ButtonProps['variant']>, string> = {
    primary: 'bg-[#FF5A1F] text-white hover:bg-[#e54e16]',
    secondary: 'bg-[#1E2128] text-[#E4E4E7] border border-[#2A2E37] hover:bg-[#272B34]',
    ghost: 'text-[#A1A1AA] hover:text-[#F4F4F5] hover:bg-[#1E2128]',
    danger: 'bg-[#991B1B]/35 text-[#FCA5A5] border border-[#EF4444]/40 hover:bg-[#991B1B]/60',
  };

  return (
    <button className={`${base} ${sizes} ${variants[variant]} ${className}`} {...rest}>
      {children}
    </button>
  );
}
