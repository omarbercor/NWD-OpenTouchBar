import React from 'react';

interface StudioLayoutProps {
  header: React.ReactNode;
  children: React.ReactNode;
}

export function StudioLayout({ header, children }: StudioLayoutProps) {
  return (
    <div className="h-screen w-screen flex flex-col bg-[#0E1013] text-[#F4F4F5] overflow-hidden">
      {header}
      <main className="flex-1 flex min-h-0 overflow-hidden">{children}</main>
    </div>
  );
}
