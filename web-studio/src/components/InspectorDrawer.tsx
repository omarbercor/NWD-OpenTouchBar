import { useI18n } from '../i18n/I18nContext';
import { ItemInspector } from '../inspector/ItemInspector';
import { ProfileSettingsPanel } from '../profile/ProfileSettingsPanel';
import type {
  ActionCatalogResponse, AudioOutputDevice, DeckItem, GlobalDefaults, InstalledApp, ProcessEntry, Profile,
} from '../types/studio';

interface InspectorDrawerProps {
  draft: Profile;
  inspectorTab: 'button' | 'profile';
  onTabChange: (tab: 'button' | 'profile') => void;
  selectedTarget: { zone: 'grid' | 'sidebar'; id: string } | null;
  selectedItem: DeckItem | null;
  globalDefaults: GlobalDefaults | null;
  assets: string[];
  processes: ProcessEntry[];
  installedApps: InstalledApp[];
  catalog: ActionCatalogResponse | null;
  audioOutputs: AudioOutputDevice[];
  onRefreshProcesses: () => void;
  onLoadInstalledApps: () => Promise<InstalledApp[]>;
  onPickExecutable: () => Promise<{ cancelled: boolean; app?: InstalledApp }>;
  onUploadAsset: (file: File) => Promise<string>;
  onRefreshAudioOutputs: () => void;
  onUploadNamedAsset: (filename: string, data: Blob) => Promise<string>;
  onPickFolder: () => Promise<string | null>;
  onSelectSidebarItem: (id: string) => void;
  onChangeProfile: (next: Profile) => void;
  onChangeItem: (updated: DeckItem) => void;
  onDeleteItem: (id: string) => void;
}

export function InspectorDrawer(props: InspectorDrawerProps) {
  const { t } = useI18n();
  return (
    <aside className="w-84 border-l border-[#222630] bg-[#121419] flex flex-col shrink-0">
      <div className="p-2 border-b border-[#222630] flex gap-1 bg-[#0E1013]">
        {(['button', 'profile'] as const).map((tab) => (
          <button
            key={tab} type="button" onClick={() => props.onTabChange(tab)}
            className={`flex-1 py-1.5 rounded-lg text-xs font-medium cursor-pointer transition-colors ${
              props.inspectorTab === tab ? 'bg-[#1E2128] text-[#F4F4F5]' : 'text-[#71717A] hover:text-[#D4D4D8]'
            }`}
          >
            {tab === 'button' ? t('drawer.tab.button') : t('drawer.tab.profile')}
          </button>
        ))}
      </div>

      <div className="flex-1 overflow-y-auto">
        {props.inspectorTab === 'profile' ? (
          <ProfileSettingsPanel
            profile={props.draft} globalDefaults={props.globalDefaults} assets={props.assets}
            processes={props.processes} installedApps={props.installedApps}
            onRefreshProcesses={props.onRefreshProcesses} onLoadInstalledApps={props.onLoadInstalledApps}
            onPickExecutable={props.onPickExecutable} onUploadAsset={props.onUploadAsset}
            onSelectSidebarItem={props.onSelectSidebarItem} onChange={props.onChangeProfile}
          />
        ) : (
          <ItemInspector
            item={props.selectedItem} zone={props.selectedTarget?.zone ?? 'grid'}
            catalog={props.catalog} audioOutputs={props.audioOutputs}
            onRefreshAudioOutputs={props.onRefreshAudioOutputs}
            onUploadNamedAsset={props.onUploadNamedAsset} onPickFolder={props.onPickFolder}
            onChange={props.onChangeItem} onDelete={props.onDeleteItem}
          />
        )}
      </div>
    </aside>
  );
}
