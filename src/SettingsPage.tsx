import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "./i18n";
import type { MovementRegion } from "./types";
import { listen } from "@tauri-apps/api/event";
import { MOVEMENT_REGION_UI_ENABLED } from "./featureFlags";

export interface Settings {
  interval_min_sec: number;
  interval_max_sec: number;
  random_interval?: boolean;
  move_pixels_min?: number;
  move_pixels_max?: number;
  simulate_move?: boolean;
  zen_jiggle?: boolean;
  movement_region?: MovementRegion;
  simulate_click?: boolean;
  click_button?: string;
  prevent_sleep?: boolean;
  pause_on_user_activity?: boolean;
  idle_resume_sec?: number;
  humanized_mode?: boolean;
  avoid_fullscreen?: boolean;
  toggle_shortcut?: string;
  language?: string;
}

type TabType = "general" | "advanced";

// Icon components
const GearIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <circle cx="8" cy="8" r="3" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path
      d="M8 1V3M8 13V15M15 8H13M3 8H1M13.364 2.636L11.95 4.05M4.05 11.95L2.636 13.364M13.364 13.364L11.95 11.95M4.05 4.05L2.636 2.636"
      stroke="currentColor"
      strokeWidth="1.2"
      strokeLinecap="round"
    />
  </svg>
);

const AdvancedIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <path
      d="M8 2L9.5 5.5L13.5 5.5L10.5 8L13.5 10.5L9.5 10.5L8 14L6.5 10.5L2.5 10.5L5.5 8L2.5 5.5L6.5 5.5L8 2Z"
      stroke="currentColor"
      strokeWidth="1.2"
      fill="none"
      strokeLinejoin="round"
    />
    <circle cx="8" cy="8" r="2" fill="currentColor" />
  </svg>
);

const ClockIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <circle cx="8" cy="8" r="6" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path
      d="M8 4V8L10 10"
      stroke="currentColor"
      strokeWidth="1.2"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);

const MouseIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <rect x="5" y="2" width="6" height="10" rx="3" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path d="M8 2V0" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
    <path d="M8 12V14" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
    <circle cx="8" cy="7" r="1" fill="currentColor" />
  </svg>
);

const SystemIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <rect x="2" y="3" width="12" height="10" rx="1" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path d="M5 3V2C5 1.44772 5.44772 1 6 1H10C10.5523 1 11 1.44772 11 2V3" stroke="currentColor" strokeWidth="1.2" />
    <circle cx="8" cy="8" r="1.5" fill="currentColor" />
    <path d="M4 13H12" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
  </svg>
);

const LanguageIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <path
      d="M8 1C4.13401 1 1 4.13401 1 8C1 11.866 4.13401 15 8 15C11.866 15 15 11.866 15 8C15 4.13401 11.866 1 8 1Z"
      stroke="currentColor"
      strokeWidth="1.2"
      fill="none"
    />
    <path
      d="M5 8C5 9.65685 6.34315 11 8 11C9.65685 11 11 9.65685 11 8C11 6.34315 9.65685 5 8 5C6.34315 5 5 6.34315 5 8Z"
      stroke="currentColor"
      strokeWidth="1.2"
      fill="none"
    />
    <path d="M1 8H15M8 1V15" stroke="currentColor" strokeWidth="1.2" />
  </svg>
);

const UserActivityIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <circle cx="8" cy="5" r="2.5" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path
      d="M3.5 13.5C3.5 11.2 5.5 9.5 8 9.5C10.5 9.5 12.5 11.2 12.5 13.5"
      stroke="currentColor"
      strokeWidth="1.2"
      strokeLinecap="round"
    />
  </svg>
);

const KeyboardIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="16" height="16" viewBox="0 0 16 16" fill="none">
    <rect x="1.5" y="3.5" width="13" height="9" rx="1.5" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path d="M4 6.5H5.5M7.25 6.5H8.75M10.5 6.5H12M5 9.5H11" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
  </svg>
);

const StayActiveBrandMark = () => (
  <svg width="22" height="22" viewBox="0 0 28 28" fill="none" aria-hidden="true">
    <defs>
      <linearGradient id="sa-brand-bg" x1="2" y1="2" x2="26" y2="26" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stopColor="#F8FAFC" />
        <stop offset="100%" stopColor="#E6EEFA" />
      </linearGradient>
    </defs>
    <rect x="2" y="2" width="24" height="24" rx="6.5" fill="url(#sa-brand-bg)" stroke="rgba(15,23,42,0.16)" strokeWidth="1.35" />
    <circle cx="14" cy="14" r="3.4" stroke="rgba(15,23,42,0.88)" strokeWidth="1.45" />
    <path
      d="M14 6.2V8.4M14 19.6V21.8M6.2 14H8.4M19.6 14H21.8M8.48 8.48L10.04 10.04M17.96 17.96L19.52 19.52M19.52 8.48L17.96 10.04M10.04 17.96L8.48 19.52"
      stroke="#3B6CF6"
      strokeWidth="1.45"
      strokeLinecap="round"
    />
  </svg>
);

const InfoIcon = ({ className }: { className?: string }) => (
  <svg className={className} width="14" height="14" viewBox="0 0 14 14" fill="none">
    <circle cx="7" cy="7" r="6" stroke="currentColor" strokeWidth="1.2" fill="none" />
    <path d="M7 4V4.01" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    <path d="M7 6V10" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
  </svg>
);

const DEFAULTS: Settings = {
  interval_min_sec: 45,
  interval_max_sec: 90,
  random_interval: true,
  move_pixels_min: 1,
  move_pixels_max: 3,
  simulate_move: true,
  zen_jiggle: true,
  movement_region: { enabled: false },
  simulate_click: true,
  click_button: "left",
  prevent_sleep: true,
  pause_on_user_activity: true,
  idle_resume_sec: 60,
  humanized_mode: false,
  avoid_fullscreen: true,
  toggle_shortcut: "CommandOrControl+Shift+S",
};

function formatShortcutParts(shortcut: string): string[] {
  if (!shortcut) return [];
  return shortcut
    .split("+")
    .map((part) => {
      const p = part.trim();
      if (p === "CommandOrControl" || p === "Super" || p === "Meta") return "⌘";
      if (p === "Control" || p === "Ctrl") return "⌃";
      if (p === "Alt" || p === "Option") return "⌥";
      if (p === "Shift") return "⇧";
      return p;
    })
    .filter(Boolean);
}

const CODE_KEY_MAP: Record<string, string> = {
  Space: "Space",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Slash: "/",
  Period: ".",
  Comma: ",",
  Semicolon: ";",
  Quote: "'",
  Backquote: "`",
};

function keyEventToShortcut(e: React.KeyboardEvent): string | null {
  if (["Meta", "Control", "Alt", "Shift"].includes(e.key)) {
    return null;
  }
  let keyName: string | null = null;
  if (e.code.startsWith("Key") && e.code.length === 4) {
    keyName = e.code.slice(3);
  } else if (e.code.startsWith("Digit") && e.code.length === 6) {
    keyName = e.code.slice(5);
  } else if (/^F([1-9]|1[0-2])$/.test(e.code)) {
    keyName = e.code;
  } else if (e.code in CODE_KEY_MAP) {
    keyName = CODE_KEY_MAP[e.code];
  }
  if (!keyName) return null;

  const isFunctionKey = /^F([1-9]|1[0-2])$/.test(keyName);
  if (!isFunctionKey && !e.metaKey && !e.ctrlKey && !e.altKey) {
    return null;
  }

  const parts: string[] = [];
  if (e.metaKey) parts.push("CommandOrControl");
  if (e.ctrlKey) parts.push("Control");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  parts.push(keyName);
  return parts.join("+");
}

export function SettingsPage() {
  const { t, language, setLanguage } = useI18n();
  const [activeTab, setActiveTab] = useState<TabType>("general");
  const [settings, setSettings] = useState<Settings>(DEFAULTS);
  const [recordingShortcut, setRecordingShortcut] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    invoke<Settings>("get_settings")
      .then((s) => {
        const next = { ...DEFAULTS, ...s };
        // Region feature is WIP — keep UI/state on the default (disabled) path.
        if (!MOVEMENT_REGION_UI_ENABLED) {
          next.movement_region = { enabled: false };
        }
        setSettings(next);
        // Sync language if it's different
        if (s.language && (s.language === "en" || s.language === "zh") && s.language !== language) {
          setLanguage(s.language);
        }
      })
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    if (!MOVEMENT_REGION_UI_ENABLED) return;
    const unlisten = listen<MovementRegion>("movement_region_selected", (e) => {
      setSettings((s) => ({
        ...s,
        movement_region: { ...(s.movement_region ?? DEFAULTS.movement_region!), ...(e.payload ?? {}) },
      }));
    });
    const unlistenInvalid = listen<{ message?: string }>("movement_region_invalid", (e) => {
      setError(e.payload?.message ?? t("settings.movementRegionInvalid"));
    });
    return () => {
      unlisten.then((u) => u());
      unlistenInvalid.then((u) => u());
    };
  }, []);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSaved(false);
    setSaving(true);
    invoke("set_settings", {
      s: {
        interval_min_sec: Number(settings.interval_min_sec),
        interval_max_sec:
          (settings.random_interval ?? DEFAULTS.random_interval)
            ? Number(settings.interval_max_sec)
            : Number(settings.interval_min_sec),
        random_interval: settings.random_interval ?? DEFAULTS.random_interval,
        move_pixels_min: Number(settings.move_pixels_min ?? DEFAULTS.move_pixels_min),
        move_pixels_max: Number(settings.move_pixels_max ?? DEFAULTS.move_pixels_max),
        simulate_move: settings.simulate_move ?? DEFAULTS.simulate_move,
        zen_jiggle: settings.zen_jiggle ?? DEFAULTS.zen_jiggle,
        movement_region: MOVEMENT_REGION_UI_ENABLED
          ? settings.movement_region ?? DEFAULTS.movement_region
          : { enabled: false },
        simulate_click: settings.simulate_click ?? DEFAULTS.simulate_click,
        click_button: settings.click_button ?? DEFAULTS.click_button,
        prevent_sleep: settings.prevent_sleep ?? DEFAULTS.prevent_sleep,
        pause_on_user_activity: settings.pause_on_user_activity ?? DEFAULTS.pause_on_user_activity,
        idle_resume_sec: Number(settings.idle_resume_sec ?? DEFAULTS.idle_resume_sec),
        humanized_mode: settings.humanized_mode ?? DEFAULTS.humanized_mode,
        avoid_fullscreen: settings.avoid_fullscreen ?? DEFAULTS.avoid_fullscreen,
        toggle_shortcut: settings.toggle_shortcut ?? DEFAULTS.toggle_shortcut,
        language: language,
      },
    })
      .then(() => {
        setSaved(true);
        setSaving(false);
        setTimeout(() => setSaved(false), 2000);
      })
      .catch((e) => {
        setError(String(e));
        setSaving(false);
      });
  };

  const renderGeneralTab = () => (
    <>
      {/* Operation Interval */}
      <div className="settings-group">
        <div className="settings-group-header">
          <ClockIcon className="section-icon" />
          <span>{t("settings.operationInterval")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.randomInterval")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.randomInterval")}
                checked={settings.random_interval ?? DEFAULTS.random_interval}
                onChange={(e) =>
                  setSettings((s) => {
                    const nextRandom = e.target.checked;
                    return {
                      ...s,
                      random_interval: nextRandom,
                      interval_max_sec: nextRandom
                        ? (s.interval_max_sec ?? DEFAULTS.interval_max_sec)
                        : (s.interval_min_sec ?? DEFAULTS.interval_min_sec),
                    };
                  })
                }
              />
            </div>
          </div>

          <div className="settings-hairline" />

          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.minimumInterval")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="number"
                className="number-input"
                aria-label={t("settings.minimumInterval")}
                min={1}
                max={600}
                value={settings.interval_min_sec}
                onChange={(e) =>
                  setSettings((s) => {
                    const nextMin = Number(e.target.value) || 1;
                    const random = s.random_interval ?? DEFAULTS.random_interval;
                    return {
                      ...s,
                      interval_min_sec: nextMin,
                      interval_max_sec: random
                        ? Math.max(Number(s.interval_max_sec ?? DEFAULTS.interval_max_sec) || 1, nextMin)
                        : nextMin,
                    };
                  })
                }
              />
              <span className="field-unit">{t("settings.seconds")}</span>
            </div>
          </div>

          {(settings.random_interval ?? DEFAULTS.random_interval) && (
            <>
              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.maximumInterval")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="number"
                    className="number-input"
                    aria-label={t("settings.maximumInterval")}
                    min={1}
                    max={600}
                    value={settings.interval_max_sec}
                    onChange={(e) =>
                      setSettings((s) => {
                        const nextMax = Number(e.target.value) || 1;
                        const min = Number(s.interval_min_sec) || 1;
                        return { ...s, interval_max_sec: Math.max(nextMax, min) };
                      })
                    }
                  />
                  <span className="field-unit">{t("settings.seconds")}</span>
                </div>
              </div>
            </>
          )}

          <div className="settings-hairline" />

          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.humanizedMode")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.humanizedMode")}
                checked={settings.humanized_mode ?? DEFAULTS.humanized_mode}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, humanized_mode: e.target.checked }))
                }
              />
            </div>
          </div>

          <div className="settings-card-hint">
            <InfoIcon className="hint-icon" />
            <span>
              {(settings.humanized_mode ?? DEFAULTS.humanized_mode)
                ? t("settings.humanizedModeHint")
                : t("settings.operationIntervalHint")}
            </span>
          </div>
        </div>
      </div>

      {/* Input Simulation */}
      <div className="settings-group">
        <div className="settings-group-header">
          <MouseIcon className="section-icon" />
          <span>{t("settings.inputSimulation")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.simulateClick")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.simulateClick")}
                checked={settings.simulate_click ?? DEFAULTS.simulate_click}
                onChange={(e) => setSettings((s) => ({ ...s, simulate_click: e.target.checked }))}
              />
            </div>
          </div>

          {(settings.simulate_click ?? DEFAULTS.simulate_click) && (
            <>
              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.clickButton")}</span>
                </div>
                <div className="settings-row-control">
                  <div className="segmented-control">
                    <button
                      type="button"
                      className={`segmented-option ${(settings.click_button ?? DEFAULTS.click_button) === "left" ? "active" : ""}`}
                      onClick={() => setSettings((s) => ({ ...s, click_button: "left" }))}
                    >
                      {t("settings.leftClick")}
                    </button>
                    <button
                      type="button"
                      className={`segmented-option ${(settings.click_button ?? DEFAULTS.click_button) === "right" ? "active" : ""}`}
                      onClick={() => setSettings((s) => ({ ...s, click_button: "right" }))}
                    >
                      {t("settings.rightClick")}
                    </button>
                  </div>
                </div>
              </div>
            </>
          )}

          <div className="settings-card-hint">
            <InfoIcon className="hint-icon" />
            <span>
              {!(settings.simulate_move ?? DEFAULTS.simulate_move) &&
              !(settings.simulate_click ?? DEFAULTS.simulate_click)
                ? t("settings.zeroPermissionHint")
                : t("settings.simulationHint")}
            </span>
          </div>
        </div>
      </div>

      {/* Movement Range */}
      <div className="settings-group">
        <div className="settings-group-header">
          <MouseIcon className="section-icon" />
          <span>{t("settings.movementRange")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.simulateMove")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.simulateMove")}
                checked={settings.simulate_move ?? DEFAULTS.simulate_move}
                onChange={(e) => setSettings((s) => ({ ...s, simulate_move: e.target.checked }))}
              />
            </div>
          </div>

          {/* Movement region UI is temporarily hidden (WIP). Flip MOVEMENT_REGION_UI_ENABLED to restore. */}
          {MOVEMENT_REGION_UI_ENABLED && (
            <>
              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.useMovementRegion")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="checkbox"
                    className="mac-switch"
                    aria-label={t("settings.useMovementRegion")}
                    checked={settings.movement_region?.enabled ?? DEFAULTS.movement_region?.enabled}
                    onChange={(e) =>
                      setSettings((s) => ({
                        ...s,
                        movement_region: {
                          ...(s.movement_region ?? DEFAULTS.movement_region!),
                          enabled: e.target.checked,
                        },
                      }))
                    }
                    disabled={!(settings.simulate_move ?? DEFAULTS.simulate_move)}
                  />
                </div>
              </div>

              {(() => {
                const region = settings.movement_region ?? DEFAULTS.movement_region!;
                const enabled = region.enabled;
                const configured =
                  region.x_min != null &&
                  region.y_min != null &&
                  region.x_max != null &&
                  region.y_max != null;
                if (!enabled) return null;
                return (
                  <>
                    <div className="settings-hairline" />
                    <div className="settings-row">
                      <div className="settings-row-text">
                        <span className="settings-row-title">{t("settings.movementRegion")}</span>
                        {configured && (
                          <span className="settings-row-desc">
                            {t("settings.regionSummary", {
                              x: String(region.x_min),
                              y: String(region.y_min),
                              width: String(Number(region.x_max) - Number(region.x_min)),
                              height: String(Number(region.y_max) - Number(region.y_min)),
                            })}
                          </span>
                        )}
                      </div>
                      <div className="settings-row-control">
                        <button
                          type="button"
                          className="mac-button secondary compact"
                          onClick={() => invoke("start_region_selection")}
                        >
                          {configured ? t("settings.reselectRegion") : t("settings.selectRegion")}
                        </button>
                        {configured && (
                          <button
                            type="button"
                            className="mac-button secondary compact"
                            onClick={() => invoke("clear_movement_region")}
                          >
                            {t("settings.clearRegion")}
                          </button>
                        )}
                      </div>
                    </div>
                  </>
                );
              })()}
            </>
          )}

          {!(settings.simulate_move ?? DEFAULTS.simulate_move) ? (
            <div className="settings-card-hint">
              <InfoIcon className="hint-icon" />
              <span>{t("settings.movementDisabledHint")}</span>
            </div>
          ) : MOVEMENT_REGION_UI_ENABLED &&
            (settings.movement_region?.enabled ?? DEFAULTS.movement_region?.enabled) ? (
            <div className="settings-card-hint">
              <InfoIcon className="hint-icon" />
              <span>{t("settings.regionEnabledDisablesRangeHint")}</span>
            </div>
          ) : (
            <>
              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.zenJiggle")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="checkbox"
                    className="mac-switch"
                    aria-label={t("settings.zenJiggle")}
                    checked={settings.zen_jiggle ?? DEFAULTS.zen_jiggle}
                    onChange={(e) =>
                      setSettings((s) => ({ ...s, zen_jiggle: e.target.checked }))
                    }
                  />
                </div>
              </div>

              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.minimumPixels")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="number"
                    className="number-input"
                    aria-label={t("settings.minimumPixels")}
                    min={0}
                    max={20}
                    value={settings.move_pixels_min ?? DEFAULTS.move_pixels_min}
                    onChange={(e) =>
                      setSettings((s) => ({ ...s, move_pixels_min: Number(e.target.value) || 0 }))
                    }
                  />
                  <span className="field-unit">px</span>
                </div>
              </div>

              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.maximumPixels")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="number"
                    className="number-input"
                    aria-label={t("settings.maximumPixels")}
                    min={0}
                    max={20}
                    value={settings.move_pixels_max ?? DEFAULTS.move_pixels_max}
                    onChange={(e) =>
                      setSettings((s) => ({ ...s, move_pixels_max: Number(e.target.value) || 0 }))
                    }
                  />
                  <span className="field-unit">px</span>
                </div>
              </div>

              <div className="settings-card-hint">
                <InfoIcon className="hint-icon" />
                <span>
                  {(settings.zen_jiggle ?? DEFAULTS.zen_jiggle)
                    ? t("settings.zenJiggleHint")
                    : t("settings.rangeHint")}
                </span>
              </div>
            </>
          )}
        </div>
      </div>

      {/* Smart Pause */}
      <div className="settings-group">
        <div className="settings-group-header">
          <UserActivityIcon className="section-icon" />
          <span>{t("settings.smartPause")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.pauseOnUserActivity")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.pauseOnUserActivity")}
                checked={settings.pause_on_user_activity ?? DEFAULTS.pause_on_user_activity}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, pause_on_user_activity: e.target.checked }))
                }
              />
            </div>
          </div>

          {(settings.pause_on_user_activity ?? DEFAULTS.pause_on_user_activity) && (
            <>
              <div className="settings-hairline" />
              <div className="settings-row">
                <div className="settings-row-text">
                  <span className="settings-row-title">{t("settings.idleResumeDelay")}</span>
                </div>
                <div className="settings-row-control">
                  <input
                    type="number"
                    className="number-input"
                    aria-label={t("settings.idleResumeDelay")}
                    min={5}
                    max={600}
                    value={settings.idle_resume_sec ?? DEFAULTS.idle_resume_sec}
                    onChange={(e) =>
                      setSettings((s) => ({
                        ...s,
                        idle_resume_sec: Number(e.target.value) || 5,
                      }))
                    }
                  />
                  <span className="field-unit">{t("settings.seconds")}</span>
                </div>
              </div>
            </>
          )}

          <div className="settings-hairline" />

          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.avoidFullscreen")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.avoidFullscreen")}
                checked={settings.avoid_fullscreen ?? DEFAULTS.avoid_fullscreen}
                onChange={(e) =>
                  setSettings((s) => ({ ...s, avoid_fullscreen: e.target.checked }))
                }
              />
            </div>
          </div>

          <div className="settings-card-hint">
            <InfoIcon className="hint-icon" />
            <span>
              {t("settings.smartPauseHint")} {t("settings.avoidFullscreenHint")}
            </span>
          </div>
        </div>
      </div>

      {/* Keyboard Shortcut */}
      <div className="settings-group">
        <div className="settings-group-header">
          <KeyboardIcon className="section-icon" />
          <span>{t("settings.keyboardShortcut")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.toggleShortcut")}</span>
            </div>
            <div className="settings-row-control">
              <div className="shortcut-controls">
                <button
                  type="button"
                  className={`shortcut-recorder ${recordingShortcut ? "recording" : ""}`}
                  onClick={() => setRecordingShortcut(true)}
                  onBlur={() => setRecordingShortcut(false)}
                  onKeyDown={(e) => {
                    if (!recordingShortcut) return;
                    e.preventDefault();
                    e.stopPropagation();
                    if (e.key === "Escape") {
                      setRecordingShortcut(false);
                      return;
                    }
                    if (
                      (e.key === "Backspace" || e.key === "Delete") &&
                      !e.metaKey &&
                      !e.ctrlKey &&
                      !e.altKey &&
                      !e.shiftKey
                    ) {
                      setSettings((s) => ({ ...s, toggle_shortcut: "" }));
                      setRecordingShortcut(false);
                      return;
                    }
                    const recorded = keyEventToShortcut(e);
                    if (recorded) {
                      setSettings((s) => ({ ...s, toggle_shortcut: recorded }));
                      setRecordingShortcut(false);
                    }
                  }}
                >
                  {recordingShortcut ? (
                    <span>{t("settings.pressShortcut")}</span>
                  ) : settings.toggle_shortcut ? (
                    formatShortcutParts(settings.toggle_shortcut).map((part, idx) => (
                      <span key={idx} className="keycap">
                        {part}
                      </span>
                    ))
                  ) : (
                    <span className="shortcut-placeholder">{t("settings.shortcutNotSet")}</span>
                  )}
                </button>
                {(settings.toggle_shortcut ?? "") !== "" && (
                  <button
                    type="button"
                    className="mac-button secondary compact"
                    onClick={() => {
                      setRecordingShortcut(false);
                      setSettings((s) => ({ ...s, toggle_shortcut: "" }));
                    }}
                  >
                    {t("settings.clearShortcut")}
                  </button>
                )}
              </div>
            </div>
          </div>

          <div className="settings-card-hint">
            <InfoIcon className="hint-icon" />
            <span>{t("settings.toggleShortcutHint")}</span>
          </div>
        </div>
      </div>
    </>
  );

  const renderAdvancedTab = () => (
    <>
      <div className="settings-group">
        <div className="settings-group-header">
          <SystemIcon className="section-icon" />
          <span>{t("settings.systemBehavior")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.preventSleep")}</span>
            </div>
            <div className="settings-row-control">
              <input
                type="checkbox"
                className="mac-switch"
                aria-label={t("settings.preventSleep")}
                checked={settings.prevent_sleep ?? DEFAULTS.prevent_sleep}
                onChange={(e) => setSettings((s) => ({ ...s, prevent_sleep: e.target.checked }))}
              />
            </div>
          </div>
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-header">
          <LanguageIcon className="section-icon" />
          <span>{t("settings.language")}</span>
        </div>
        <div className="settings-card">
          <div className="settings-row">
            <div className="settings-row-text">
              <span className="settings-row-title">{t("settings.language")}</span>
            </div>
            <div className="settings-row-control">
              <div className="language-selector">
                <button
                  type="button"
                  className={`language-option ${language === "en" ? "active" : ""}`}
                  onClick={() => setLanguage("en")}
                >
                  {t("settings.english")}
                </button>
                <button
                  type="button"
                  className={`language-option ${language === "zh" ? "active" : ""}`}
                  onClick={() => setLanguage("zh")}
                >
                  {t("settings.chinese")}
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </>
  );

  return (
    <div className="preferences-window">
      <div className="preferences-header">
        <div className="preferences-brand">
          <StayActiveBrandMark />
          <span className="preferences-brand-title">{t("settings.title")}</span>
        </div>
        <div className="preferences-tabs">
          <div
            className={`preferences-tab ${activeTab === "general" ? "active" : ""}`}
            onClick={() => setActiveTab("general")}
          >
            <GearIcon className="tab-icon" />
            <span>{t("settings.general")}</span>
          </div>
          <div
            className={`preferences-tab ${activeTab === "advanced" ? "active" : ""}`}
            onClick={() => setActiveTab("advanced")}
          >
            <AdvancedIcon className="tab-icon" />
            <span>{t("settings.advanced")}</span>
          </div>
        </div>
      </div>

      <div className="preferences-content-wrapper">
        <div className="preferences-content">
          {activeTab === "general" && renderGeneralTab()}
          {activeTab === "advanced" && renderAdvancedTab()}

          {error && (
            <div className="preferences-message error">
              {error}
            </div>
          )}
          {saved && (
            <div className="preferences-message success">
              {t("settings.saved")}
            </div>
          )}
        </div>

        <div className="preferences-actions">
          <button
            type="button"
            className="mac-button secondary"
            onClick={() => {
              invoke<Settings>("get_settings")
                .then((s) => setSettings({ ...DEFAULTS, ...s }))
                .catch((e) => setError(String(e)));
            }}
          >
            {t("common.reset")}
          </button>
          <button
            type="button"
            className="mac-button primary"
            onClick={handleSubmit}
            disabled={saving}
          >
            {saving ? t("common.saving") : t("common.save")}
          </button>
        </div>
      </div>
    </div>
  );
}

