/* macOS only: shows whether the Companion may type into Kiro Crew (the
 * Accessibility permission) and how to turn it on. Renders nothing on
 * Windows. The permission is requested only when the user presses "Allow";
 * the settings pane URL is fixed in the backend. */
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

import { HOST_OS } from "../app/platform";
import { Card, StateBadge } from "./primitives";

type AxState = "granted" | "denied" | "not_applicable";

export function MacAccessibilityRow({ t }: { t: (key: string) => string }) {
  const [state, setState] = useState<AxState>("not_applicable");
  const check = useCallback(async () => {
    try {
      setState(await invoke<AxState>("mac_accessibility_status"));
    } catch {
      setState("denied"); // unknown counts as off: the backend fails closed too
    }
  }, []);

  useEffect(() => {
    if (HOST_OS === "macos") void check();
  }, [check]);

  if (HOST_OS !== "macos" || state === "not_applicable") return null;
  const granted = state === "granted";
  return (
    <Card title={t("perm.ax.title")}>
      <div className="kc-field" style={{ marginTop: 0 }}>
        <StateBadge tone={granted ? "success" : "warning"}>{granted ? t("perm.ax.granted") : t("perm.ax.denied")}</StateBadge>
        <span className="kc-muted kc-note">{t("perm.ax.why")}</span>
      </div>
      {!granted && (
        <div className="kc-field">
          <button
            type="button"
            className="kc-btn"
            onClick={async () => {
              try {
                setState(await invoke<AxState>("mac_accessibility_request"));
              } catch {
                setState("denied");
              }
            }}
          >
            {t("perm.ax.allow")}
          </button>
          <button type="button" className="kc-btn ghost" onClick={() => void invoke("mac_open_accessibility_settings").catch(() => {})}>
            {t("perm.ax.open")}
          </button>
          <button type="button" className="kc-btn ghost" onClick={() => void check()}>
            {t("perm.ax.check")}
          </button>
        </div>
      )}
    </Card>
  );
}
