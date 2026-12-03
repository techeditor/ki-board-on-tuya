/* Host platform for UI wording (macOS port, internal macOS migration plan §6).
 * The desktop app runs in WebView2 on Windows and WKWebView on macOS; both report
 * the OS in the user agent. Anything that is not macOS renders exactly as before. */

export type HostOs = "windows" | "macos";

export function detectOs(userAgent: string): HostOs {
  return /Macintosh|Mac OS X/.test(userAgent) ? "macos" : "windows";
}

export const HOST_OS: HostOs =
  typeof navigator === "undefined" ? "windows" : detectOs(navigator.userAgent);

export type ShortcutKind = "jump" | "instance" | "commandBar";

/** Label of a Kiro Crew shortcut on this host. Crew 0.13.1 on macOS:
 *  jump to chat ⌃N, switch instance ⌘N, command bar ⌘K. */
export function shortcut(kind: ShortcutKind, n?: number, os: HostOs = HOST_OS): string {
  const num = n === undefined ? "N" : String(n);
  if (os === "macos") {
    if (kind === "jump") return `⌃${num}`;
    if (kind === "instance") return `⌘${num}`;
    return "⌘K";
  }
  if (kind === "jump") return `Alt+${num}`;
  if (kind === "instance") return `Ctrl+${num}`;
  return "Ctrl+K";
}
