import { useState } from 'react';
import { InspectorDrawer } from './components/InspectorDrawer';
import { PairingTokenGate } from './components/PairingTokenGate';
import { useProfileDraft } from './hooks/useProfileDraft';
import { useStudioApi } from './hooks/useStudioApi';
import { useI18n } from './i18n/I18nContext';
import { ImportProfileModal } from './molecules/ImportProfileModal';
import { DeckCanvas } from './organisms/DeckCanvas';
import { ProfileSidebar } from './organisms/ProfileSidebar';
import { TopHeader, type StudioTab } from './organisms/TopHeader';
import { SettingsView } from './settings/SettingsView';
import { StudioLayout } from './templates/StudioLayout';

export function App() {
  const { t } = useI18n();
  const api = useStudioApi();
  const [activeTab, setActiveTab] = useState<StudioTab>('decks');
  const [importOpen, setImportOpen] = useState(false);
  const [connectingTablet, setConnectingTablet] = useState(false);
  const [tabletNotice, setTabletNotice] = useState<string | null>(null);
  const pd = useProfileDraft(api);

  const handleConnectTablet = async () => {
    setConnectingTablet(true);
    setTabletNotice(null);
    try {
      const res = await api.connectTablet();
      setTabletNotice(res.message);
    } catch (err) {
      setTabletNotice(err instanceof Error ? err.message : t('header.tabletConnectFailed'));
    } finally {
      setConnectingTablet(false);
    }
  };

  const handlePickFolder = async () => {
    const res = await api.pickFolder();
    return !res.cancelled && res.path ? res.path : null;
  };

  if (!api.token) {
    return <PairingTokenGate onConnect={api.updateToken} />;
  }

  return (
    <StudioLayout
      header={
        <TopHeader
          activeTab={activeTab} onTabChange={setActiveTab}
          telemetry={api.telemetry} devices={api.devices}
          dirty={pd.dirty} saving={pd.saving} notice={tabletNotice ?? pd.notice}
          connectingTablet={connectingTablet} onConnectTablet={() => void handleConnectTablet()}
          onSaveProfile={pd.handleSaveProfile}
        />
      }
    >
      {api.error && (
        <div className="p-4 text-xs font-mono text-[#FCA5A5]">
          {t('app.errorPrefix')} {api.error} —{' '}
          <button type="button" className="underline cursor-pointer" onClick={() => void api.reload()}>
            {t('app.retry')}
          </button>
        </div>
      )}

      {activeTab === 'settings' ? (
        <SettingsView
          telemetry={api.telemetry} thresholds={api.thresholds} globalDefaults={api.globalDefaults}
          catalog={api.catalog} audioOutputs={api.audioOutputs} devices={api.devices} token={api.token}
          onRefreshAudioOutputs={() => void api.refreshAudioOutputs()}
          onUploadNamedAsset={api.uploadNamedAsset} onPickFolder={handlePickFolder}
          onSaveThresholds={api.saveTelemetryThresholds} onSaveGlobalDefaults={api.saveGlobalDefaults}
          onApplyGlobalThemeToAll={api.applyGlobalThemeToAll}
          onConnectTablet={api.connectTablet} onInstallTabletApk={api.installTabletApk}
        />
      ) : (
        <>
          <ProfileSidebar
            profiles={api.profiles} globalDefaults={api.globalDefaults} selectedId={pd.selectedId}
            onSelect={pd.selectProfile} onCreate={pd.handleCreateProfile}
            onOpenImport={() => setImportOpen(true)} onDelete={pd.handleDeleteProfile}
          />

          {pd.draft ? (
            <DeckCanvas
              profile={pd.draft} globalDefaults={api.globalDefaults} activePage={pd.activePage} pageCount={pd.pageCount}
              effectiveSidebar={pd.effectiveSidebar}
              selectedTarget={pd.selectedTarget} telemetry={api.telemetry}
              onSelectPage={pd.setActivePage} onAddPage={pd.handleAddPage} onDeletePage={pd.handleDeletePage}
              onSelectGridItem={(id) => { pd.setSelectedTarget({ zone: 'grid', id }); pd.setInspectorTab('button'); }}
              onSelectSidebarItem={(id) => { pd.setSelectedTarget({ zone: 'sidebar', id }); pd.setInspectorTab('button'); }}
              onCustomizeSidebarForApp={pd.handleCustomizeSidebarForApp}
              onAddAtSlot={pd.handleAddAtSlot} onSwapPositions={pd.handleSwapPositions}
            />
          ) : (
            <div className="flex-1 flex items-center justify-center text-xs font-mono text-[#71717A]">
              {api.loading ? t('app.loadingStudio') : t('app.noProfiles')}
            </div>
          )}

          {pd.draft && (
            <InspectorDrawer
              draft={pd.draft} inspectorTab={pd.inspectorTab} onTabChange={pd.setInspectorTab}
              selectedTarget={pd.selectedTarget} selectedItem={pd.selectedItem}
              globalDefaults={api.globalDefaults} assets={api.assets}
              processes={api.processes} installedApps={api.installedApps}
              catalog={api.catalog} audioOutputs={api.audioOutputs}
              onRefreshProcesses={() => void api.refreshProcesses()}
              onLoadInstalledApps={api.refreshInstalledApps} onPickExecutable={api.pickExecutable}
              onUploadAsset={api.uploadAsset}
              onRefreshAudioOutputs={() => void api.refreshAudioOutputs()}
              onUploadNamedAsset={api.uploadNamedAsset} onPickFolder={handlePickFolder}
              onSelectSidebarItem={(id) => { pd.setSelectedTarget({ zone: 'sidebar', id }); pd.setInspectorTab('button'); }}
              onChangeProfile={pd.updateDraft} onChangeItem={pd.handleUpdateItem} onDeleteItem={pd.handleDeleteItem}
            />
          )}
        </>
      )}

      {importOpen && (
        <ImportProfileModal
          existingIds={api.profiles.map((p) => p.id)} existingAssets={api.assets}
          globalDefaults={api.globalDefaults} presets={api.catalog?.presets ?? []}
          onFetchAiPrompt={api.fetchAiPrompt}
          onImport={pd.handleImportProfile} onClose={() => setImportOpen(false)}
        />
      )}
    </StudioLayout>
  );
}
export default App;
