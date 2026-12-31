import type { AppSnapshot, DeviceSummary } from "./types";

export type PhoneButton = "back" | "home" | "recents" | "volume_up" | "volume_down" | "power" | "lock" | "swipe_back";
export type PreviewAction =
  | { kind: "tap"; x: number; y: number }
  | { kind: "swipe"; x: number; y: number; to_x: number; to_y: number; duration_ms: number }
  | { kind: "key"; key: Exclude<PhoneButton, "swipe_back"> };

// Work in image pixels so SVG's xMidYMid meet matches object-fit: contain.
export function proposalMarker(action: PreviewAction, width: number, height: number) {
  if (action.kind === "key") return null;
  const x = action.x * width;
  const y = action.y * height;
  if (action.kind === "tap") return { x, y, tip: null };
  const toX = action.to_x * width;
  const toY = action.to_y * height;
  const angle = Math.atan2(toY - y, toX - x) * 180 / Math.PI;
  return { x, y, tip: { x: toX, y: toY, angle } };
}

export function phoneButtons(device: DeviceSummary): PhoneButton[] {
  if (device.platform === "android") return ["back", "home", "recents", "volume_up", "volume_down", "power"];
  if (device.platform === "ios") {
    return device.is_simulator
      ? ["swipe_back", "home", "lock"]
      : ["swipe_back", "home", "volume_up", "volume_down", "lock"];
  }
  return [];
}

export function buttonAction(button: PhoneButton): PreviewAction {
  if (button === "swipe_back") {
    return { kind: "swipe", x: 0, y: 0.5, to_x: 0.8, to_y: 0.5, duration_ms: 320 };
  }
  return { kind: "key", key: button };
}

export function privacyTarget(snapshot: AppSnapshot) {
  const device = snapshot.active_device ?? snapshot.devices.find((d) => d.id === snapshot.selected_device);
  if (snapshot.private_input || !device || device.is_simulator || device.connection !== "usb" ||
      device.status !== "online" || !["android", "ios"].includes(device.platform)) return null;
  return device.id;
}

export function tapTarget(snapshot: AppSnapshot, hasFrames: boolean) {
  const localReady = ["preview_only", "streaming", "controlling"].includes(snapshot.phase) ||
    (snapshot.phase === "connecting" && snapshot.cloud_active);
  if (snapshot.private_input || !hasFrames || !localReady) return null;
  const active = snapshot.active_device;
  return active?.status === "online" ? active.id : null;
}

export function stopCommand(snapshot: AppSnapshot, aiBusy = false) {
  return snapshot.cloud_active || aiBusy ? "stop_ai" : "disconnect_device";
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
  clampEnd = false,
) {
  const scale = Math.min(rect.width / width, rect.height / height);
  const w = width * scale;
  const h = height * scale;
  let x = (clientX - rect.left - (rect.width - w) / 2) / w;
  let y = (clientY - rect.top - (rect.height - h) / 2) / h;
  if (clampEnd) {
    // Captured pointers can end outside the image. Keep the far edge inside [0, 1).
    x = Math.max(0, Math.min(1 - Number.EPSILON, x));
    y = Math.max(0, Math.min(1 - Number.EPSILON, y));
  }
  return x >= 0 && x < 1 && y >= 0 && y < 1 ? { x, y, width, height } : null;
}

type PointerSample = Pick<PointerEvent, "clientX" | "clientY" | "timeStamp">;
const TAP_SLOP_PX = 5;

export function movedPastTap(start: PointerSample, end: PointerSample) {
  return Math.hypot(end.clientX - start.clientX, end.clientY - start.clientY) > TAP_SLOP_PX;
}

export function gestureAction(
  rect: Pick<DOMRect, "left" | "top" | "width" | "height">,
  width: number,
  height: number,
  start: PointerSample,
  end: PointerSample,
  dragged: boolean,
): PreviewAction | null {
  const from = framePoint(rect, width, height, start.clientX, start.clientY);
  const swipe = movedPastTap(start, end);
  const to = framePoint(rect, width, height, end.clientX, end.clientY, swipe);
  if (!from || !to) return null;
  if (!swipe) return dragged ? null : { kind: "tap", x: to.x, y: to.y };
  // A drag straight out of the near edge must not become a stationary press.
  const scale = Math.min(rect.width / width, rect.height / height);
  if (Math.hypot((to.x - from.x) * width, (to.y - from.y) * height) * scale <= TAP_SLOP_PX) return null;
  return {
    kind: "swipe", x: from.x, y: from.y, to_x: to.x, to_y: to.y,
    duration_ms: Math.max(80, Math.min(1500, Math.round(end.timeStamp - start.timeStamp))),
  };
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
