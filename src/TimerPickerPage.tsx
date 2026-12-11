import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useI18n } from "./i18n";

function getDefaultTargetTime() {
  const target = new Date(Date.now() + 30 * 60 * 1000);
  return {
    hour: target.getHours(),
    minute: target.getMinutes(),
  };
}

export function TimerPickerPage() {
  const { t } = useI18n();
  const initial = getDefaultTargetTime();
  const [hour, setHour] = useState(initial.hour);
  const [minute, setMinute] = useState(initial.minute);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const unlisten = listen("timer_picker_opened", () => {
      const next = getDefaultTargetTime();
      setHour(next.hour);
      setMinute(next.minute);
      setError(null);
    });
    return () => {
      unlisten.then((u) => u());
    };
  }, []);

  async function handleOk() {
    setError(null);
    try {
      await invoke("set_timer_custom", { hour, minute });
      await getCurrentWindow().close();
    } catch (e) {
      setError(String(e));
    }
  }

  async function handleCancel() {
    try {
      await getCurrentWindow().close();
    } catch (e) {
      console.error("Failed to close timer picker:", e);
    }
  }

  return (
    <div className="timer-picker-page">
      <h2>{t("timer.title")}</h2>
      <div className="timer-picker-form">
        <div className="timer-picker-row">
          <label>{t("timer.hour")}</label>
          <input
            type="number"
            className="number-input"
            min={0}
            max={23}
            value={hour}
            onChange={(e) => {
              const val = Math.max(0, Math.min(23, Number(e.target.value) || 0));
              setHour(val);
            }}
          />
          <span className="field-unit">:</span>
          <label>{t("timer.minute")}</label>
          <input
            type="number"
            className="number-input"
            min={0}
            max={59}
            value={minute}
            onChange={(e) => {
              const val = Math.max(0, Math.min(59, Number(e.target.value) || 0));
              setMinute(val);
            }}
          />
        </div>
        {error && (
          <div className="preferences-message error">
            {error}
          </div>
        )}
        <div className="timer-picker-actions">
          <button type="button" className="mac-button secondary" onClick={handleCancel}>
            {t("common.cancel")}
          </button>
          <button type="button" className="mac-button primary" onClick={handleOk}>
            {t("common.ok")}
          </button>
        </div>
      </div>
    </div>
  );
}
