import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export function isTauriEnv() {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export async function callBackend(cmd, args = {}) {
  if (!isTauriEnv()) {
    throw new Error("Tauri runtime недоступен (открыто в браузере)");
  }
  return await invoke(cmd, args);
}

export async function subscribeEvent(eventName, handler) {
  if (!isTauriEnv()) return () => {};
  return await listen(eventName, (ev) => handler(ev.payload));
}

export const windowControls = {
  minimize: async () => {
    if (isTauriEnv()) await getCurrentWindow().minimize();
  },
  toggleMaximize: async () => {
    if (isTauriEnv()) await getCurrentWindow().toggleMaximize();
  },
  close: async () => {
    if (isTauriEnv()) await getCurrentWindow().close();
  },
  startDragging: async () => {
    if (isTauriEnv()) await getCurrentWindow().startDragging();
  },
};
