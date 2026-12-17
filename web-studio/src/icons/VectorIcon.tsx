import { CircleIcon } from '@hugeicons/core-free-icons';
import { HugeiconsIcon } from '@hugeicons/react';
import { LUCIDE_ICON_MAP } from './LucideIconCatalog';

interface VectorIconProps {
  name?: string;
  className?: string;
}

export function VectorIcon({ name = '', className = 'w-5 h-5' }: VectorIconProps) {
  const entry = LUCIDE_ICON_MAP[name];
  const icon = entry?.icon ?? CircleIcon;
  return <HugeiconsIcon icon={icon} className={className} color="currentColor" strokeWidth={1.75} />;
}
