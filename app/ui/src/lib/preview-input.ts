import type { AppSnapshot } from "./types";

export function privacyTarget(snapshot: AppSnapshot) {
  const device = snapshot.active_device ?? snapshot.devices.find((d) => d.id === snapshot.selected_device);
  if (snapshot.private_input || !device || device.is_simulator || device.connection !== "usb" ||
      device.status !== "online" || !["android", "ios"].includes(device.platform)) return null;
  return device.id;
}

export function tapTarget(snapshot: AppSnapshot, hasFrames: boolean) {
  if (snapshot.private_input || !hasFrames || !["preview_only", "streaming", "controlling"].includes(snapshot.phase)) {
    return null;
  }
  const active = snapshot.active_device;
  return active?.status === "online" ? active.id : null;
}

export function recordingControls(snapshot: AppSnapshot, hasFrames: boolean) {
  if (snapshot.private_input) return null;
  const { recording } = snapshot;
  // Stop and reveal remain available even when the stream loses its frames.
  const busy = recording?.phase === "recording" || recording?.phase === "saving";
  const deviceId = busy ? null : tapTarget(snapshot, hasFrames);
  return recording || deviceId ? { recording, deviceId } : null;
}

export function recordingTime(elapsedMs: number) {
  const seconds = Math.max(0, Math.floor(elapsedMs / 1000));
  const hours = Math.floor(seconds / 3600);
  const parts = [Math.floor(seconds / 60) % 60, seconds % 60];
  if (hours) parts.unshift(hours);
  return parts.map((n) => String(n).padStart(2, "0")).join(":");
}

// The canvas fills the phone rim, but object-fit: contain may pad either axis.
export function framePoint(
  rect: Pick<DOMRect, "left" | "top" | "width" | "height">,
  width: number,
  height: number,
  clientX: number,
  clientY: number,
) {
  const scale = Math.min(rect.width / width, rect.height / height);
  const w = width * scale;
  const h = height * scale;
  const x = (clientX - rect.left - (rect.width - w) / 2) / w;
  const y = (clientY - rect.top - (rect.height - h) / 2) / h;
  return x >= 0 && x < 1 && y >= 0 && y < 1 ? { x, y, width, height } : null;
}

export function apkTarget(snapshot: AppSnapshot) {
  if (snapshot.private_input) return undefined;
  const id = snapshot.active_device?.id ?? snapshot.selected_device;
  return snapshot.devices.find(
    (device) => device.id === id && device.platform === "android" && device.status === "online",
  );
}

export function apkDropError(
  paths: string[],
  deviceId: string | undefined,
  enteredId: string | undefined,
  installing: boolean,
) {
  if (installing) return "errors.apk_installing";
  if (paths.length !== 1 || !/\.apk$/i.test(paths[0])) return "errors.apk_invalid";
  if (!deviceId || deviceId !== enteredId) return "errors.apk_target";
  return null;
}
