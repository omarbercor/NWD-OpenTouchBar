import { Button } from '../atoms/Button';
import { useI18n } from '../i18n/I18nContext';
import { VectorIcon } from '../icons/VectorIcon';

interface PagePagerBarProps {
  activePage: number;
  pageCount: number;
  onSelectPage: (page: number) => void;
  onAddPage: () => void;
  onDeletePage: (page: number) => void;
}

export function PagePagerBar({
  activePage,
  pageCount,
  onSelectPage,
  onAddPage,
  onDeletePage,
}: PagePagerBarProps) {
  const { t } = useI18n();
  return (
    <div className="mb-2.5 flex items-center gap-1.5 flex-wrap justify-center">
      {Array.from({ length: pageCount }).map((_, idx) => (
        <button
          key={idx}
          type="button"
          onClick={() => onSelectPage(idx)}
          className={`px-2.5 py-1 rounded-lg text-[11px] font-mono border cursor-pointer transition-colors ${
            idx === activePage
              ? 'bg-[#1E2128] border-[#FF5A1F] text-[#F4F4F5]'
              : 'bg-[#121419] border-[#252932] text-[#71717A] hover:text-[#D4D4D8]'
          }`}
        >
          {t('pager.pageLabel', { num: idx + 1 })}
        </button>
      ))}
      <Button type="button" size="sm" variant="secondary" onClick={onAddPage}>
        <span className="inline-flex items-center gap-1">
          <VectorIcon name="plus" className="w-3 h-3" /> {t('pager.addPage')}
        </span>
      </Button>
      {pageCount > 1 && (
        <Button type="button" size="sm" variant="danger" onClick={() => onDeletePage(activePage)}>
          <span className="inline-flex items-center gap-1">
            <VectorIcon name="trash" className="w-3 h-3" /> {t('pager.deletePage', { num: activePage + 1 })}
          </span>
        </Button>
      )}
    </div>
  );
}

interface PageDotsPreviewProps {
  activePage: number;
  pageCount: number;
  accentColor: string;
  onSelectPage: (page: number) => void;
}

export function PageDotsPreview({
  activePage,
  pageCount,
  accentColor,
  onSelectPage,
}: PageDotsPreviewProps) {
  const { t } = useI18n();
  if (pageCount <= 1) return null;
  return (
    <div className="flex items-center gap-1 shrink-0">
      {Array.from({ length: pageCount }).map((_, idx) => {
        const active = idx === activePage;
        return (
          <button
            key={idx}
            type="button"
            title={t('pager.pageLabel', { num: idx + 1 })}
            onClick={() => onSelectPage(idx)}
            className="p-1 cursor-pointer flex items-center justify-center"
          >
            <span
              className="block h-1.5 rounded-full transition-all"
              style={{
                width: active ? '18px' : '6px',
                backgroundColor: active ? accentColor : '#52525B',
              }}
            />
          </button>
        );
      })}
    </div>
  );
}
