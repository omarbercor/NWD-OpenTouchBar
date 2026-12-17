export type TelemetrySeverity = 'normal' | 'warn' | 'danger';

export interface MetricThreshold {
  warn: number;
  danger: number;
}

export interface TelemetryThresholds {
  cpu_percent: MetricThreshold;
  ram_percent: MetricThreshold;
  gpu_temp_c: MetricThreshold;
  gpu_percent: MetricThreshold;
}

export interface TelemetrySnapshot {
  metrics: Record<string, number>;
  levels?: Record<string, TelemetrySeverity>;
}

export interface GridConfig {
  rows: number;
  cols: number;
  gap_px: number;
}

export interface IdleModeConfig {
  renderer: string;
  after_seconds: number;
}

export type BackgroundMode = 'solid' | 'image' | 'desktop_wallpaper';

export interface ThemeConfig {
  background_mode: BackgroundMode;
  background_color: string;
  background_asset: string | null;
  background_hash: string | null;
  overlay_opacity: number;
  inherit_global_accent?: boolean;
  accent_color: string;
  corner_shape: string;
  font_style: string;
}

export type IconSpec =
  | string
  | {
      name?: string;
      active_name?: string;
      asset?: string;
      show_label?: boolean;
      use_app_icon?: boolean;
    };

export interface MacroStep {
  key: string;
  event: 'tap' | 'down' | 'up';
  delay_ms: number;
}

export type ActionConfig =
  | { kind: 'shortcut'; keys: string[] }
  | { kind: 'macro'; steps: MacroStep[] }
  | { kind: 'targeted_shortcut'; target_exe: string; keys: string[] }
  | { kind: 'audio'; target: string; target_exe?: string; operation: string }
  | { kind: 'audio_output'; operation: string; devices: string[]; device?: string }
  | { kind: 'media'; operation: string }
  | { kind: 'display'; mode: string; modes?: string[] }
  | { kind: 'launch_app'; target: string; args: string[]; focus_if_running: boolean }
  | { kind: 'explorer'; path?: string }
  | { kind: 'radio'; target: string; operation: string }
  | { kind: 'open_url'; url: string }
  | { kind: 'system'; operation: string; page?: string }
  | { kind: 'power'; operation: string };

export interface ItemFeedbackConfig {
  active_state?: 'none' | 'subtle' | 'accent' | 'danger';
  show_subtitle?: boolean;
}

export interface DeckItem {
  id: string;
  preset?: string;
  page?: number;
  row: number;
  col: number;
  row_span: number;
  col_span: number;
  type: 'button' | 'slider' | 'telemetry';
  label?: string;
  icon?: IconSpec;
  icon_hash?: string | null;
  action?: ActionConfig;
  feedback?: ItemFeedbackConfig;
  metrics?: string[];
  control?: string;
  min?: number;
  max?: number;
}

export interface SidebarConfig {
  visible: boolean;
  items: DeckItem[];
}

export interface GlobalDefaults {
  accent_color: string;
  corner_shape: string;
  background_mode: BackgroundMode;
  background_color: string;
  overlay_opacity: number;
  default_sidebar: SidebarConfig;
}

export interface Profile {
  schema_version: number;
  id: string;
  name: string;
  target_exe: string | null;
  target_exes: string[];
  grid: GridConfig;
  inherit_global_sidebar: boolean;
  sidebar: SidebarConfig | null;
  idle_mode: IdleModeConfig | null;
  theme: ThemeConfig;
  items: DeckItem[];
}

export interface ConnectedDevice {
  device_id: string;
  device_model: string;
  android_sdk: number;
  screen: string;
  battery_pct: number | null;
  battery_temp_c: number | null;
  is_charging: boolean | null;
}

export interface ProcessEntry {
  exe_name: string;
  window_title: string;
  is_active: boolean;
}

export interface InstalledApp {
  name: string;
  exe_name: string;
  exe_path: string;
}

export interface AudioOutputDevice {
  id: string;
  name: string;
  is_default: boolean;
}

export interface ActionCatalogEntry {
  kind: string;
  label: string;
  category: string;
  description: string;
  options: string[];
}

export interface KeyGroup {
  group: string;
  keys: string[];
}

export interface PresetCatalogEntry {
  id: string;
  label: string;
  category: string;
  description: string;
  icon_name: string;
  active_icon_name?: string;
  action: ActionConfig;
}

export interface ActionCatalogResponse {
  actions: ActionCatalogEntry[];
  presets?: PresetCatalogEntry[];
  icons: string[];
  key_groups: KeyGroup[];
}

export interface TabletCommandResult {
  ok: boolean;
  status: string;
  message: string;
}
