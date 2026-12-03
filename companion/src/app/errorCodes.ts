/* Errors the backend sends as a code instead of English prose (src-tauri/src/ui_error.rs):
 * `code` or `code:detail`. The detail is raw text (an OS error, an endpoint) and fills the
 * {detail} slot of the sentence; an `a:b` pair of details fills {d1} and {d2}. Anything that is
 * not a known code, such as the prose of an older backend, is shown as it is. */

export type Translate = (key: string, vars?: Record<string, string | number>) => string;

/** Error code -> i18n key. */
export const ERROR_CODE_KEYS: Record<string, string> = {
  ble_not_paired: "conn.error.bleNotPaired",
  usb_required: "conn.error.usbRequired",
  crew_api_unavailable: "conn.error.crewApiUnavailable",
  connect_in_progress: "conn.error.connectInProgress",
  ble_device_required: "conn.transport.scanFirst",
  already_connected: "conn.error.alreadyConnected",
  already_connected_usb: "conn.error.alreadyConnectedUsb",
  already_connected_ble: "conn.error.alreadyConnectedBle",
  device_not_connected: "conn.error.deviceNotConnected",
  ssid_required: "conn.error.ssid",
  ssid_length: "conn.error.ssidLength",
  license_required: "conn.error.licRequired",
  pid_invalid: "conn.error.pidInvalid",
  usb_port_not_found: "conn.error.usbPortNotFound",
  usb_connect_failed: "conn.error.usbConnectFailed",
  ble_connect_failed: "conn.error.bleConnectFailed",
  ble_device_not_found: "conn.error.bleDeviceNotFound",
  ble_no_adapter: "conn.error.bleNoAdapter",
  ble_link_closed: "conn.error.bleLinkClosed",
  ble_key_rejected: "conn.error.bleKeyRejected",
  ble_pick_keyboard: "conn.error.blePickKeyboard",
  ble_pair_failed: "conn.error.blePairFailed",
  ble_pair_cancelled: "conn.error.blePairCancelled",
  ble_pair_timeout: "conn.error.blePairTimeout",
  ble_pair_no_window: "conn.error.blePairNoWindow",
  ble_pair_no_answer: "conn.error.blePairNoAnswer",
  ble_pair_refused: "conn.error.blePairRefused",
  ble_pair_nonce_mismatch: "conn.error.blePairNonceMismatch",
  ble_pair_key_id_mismatch: "conn.error.blePairKeyIdMismatch",
  ble_pair_running: "conn.error.blePairRunning",
  ble_pair_none_running: "conn.error.blePairNoneRunning",
  ble_pair_ended: "conn.error.blePairEnded",
  ota_file_unreadable: "ota.error.fileUnreadable",
  ota_load_failed: "ota.error.loadFailed",
  ota_running: "ota.error.running",
  ota_needs_usb: "ota.error.needsUsb",
  ota_no_usb_update: "ota.error.noUsbUpdate",
  ota_no_key: "ota.error.noKey",
  ota_pick_file: "ota.error.pickFile",
  ota_key_mismatch: "ota.error.keyMismatch",
  ota_none_running: "ota.error.noneRunning",
  ota_installing: "ota.error.installing",
};

const CODE = /^([a-z][a-z0-9_]*)(?::([\s\S]*))?$/;

/** Translated text of a backend error; the original text when it is not a known code. */
export function localizeError(text: string, t: Translate): string {
  const m = CODE.exec(text.trim());
  const key = m ? ERROR_CODE_KEYS[m[1]] : undefined;
  if (!m || !key) return text;
  const detail = m[2] ?? "";
  const i = detail.indexOf(":");
  return t(key, { detail, d1: i < 0 ? detail : detail.slice(0, i), d2: i < 0 ? "" : detail.slice(i + 1) });
}
