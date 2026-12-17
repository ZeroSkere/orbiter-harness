import type { AuxTab } from "./types";

export interface UiPreferences {
  sidebarCollapsed: boolean;
  auxOpen: boolean;
  auxWidth: number;
  auxTab: AuxTab;
}

const KEY = "orbiter-harness:ui-prefs:v1";

const DEFAULTS: UiPreferences = {
  sidebarCollapsed: false,
  auxOpen: true,
  auxWidth: 320,
  auxTab: "quota",
};

export function loadPreferences(): UiPreferences {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return DEFAULTS;
    const parsed = JSON.parse(raw) as Partial<UiPreferences>;
    return {
      sidebarCollapsed: Boolean(parsed.sidebarCollapsed ?? DEFAULTS.sidebarCollapsed),
      auxOpen: Boolean(parsed.auxOpen ?? DEFAULTS.auxOpen),
      auxWidth: Math.min(560, Math.max(280, Number(parsed.auxWidth) || DEFAULTS.auxWidth)),
      auxTab: (parsed.auxTab as AuxTab) || DEFAULTS.auxTab,
    };
  } catch {
    return DEFAULTS;
  }
}

export function savePreferences(prefs: UiPreferences): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {}
}
