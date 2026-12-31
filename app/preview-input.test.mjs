import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { handleCommandEnter } from "./ui/src/lib/command-input.ts";
import { downloadPercent, modelAction, modelSize } from "./ui/src/lib/models.ts";
import {
  apkDropError, apkTarget, buttonAction, framePoint, gestureAction, phoneButtons, privacyTarget,
  proposalMarker, recordingControls, recordingTime, stopCommand, tapTarget,
} from "./ui/src/lib/preview-input.ts";

test("IME confirmation keeps the draft until a separate Enter press", () => {
  let sent = 0;
  function press({ key = "Enter", isComposing = false, keyCode = 13, shiftKey = false, repeat = false } = {}) {
    let prevented = false;
    handleCommandEnter({
      key, shiftKey, repeat,
      nativeEvent: { isComposing, keyCode },
      preventDefault() { prevented = true; },
    }, () => sent++);
    return prevented;
  }

  assert.equal(press({ isComposing: true }), false);
  assert.equal(press({ keyCode: 229, isComposing: false }), false);
  assert.equal(press({ repeat: true }), true);
  assert.equal(press({ shiftKey: true }), false);
  assert.equal(press({ key: "a", keyCode: 65 }), false);
  assert.equal(sent, 0);
  assert.equal(press(), true);
  assert.equal(sent, 1);
});

const rect = { left: 15, top: 32, width: 300, height: 300 };

test("portrait taps use frame pixels and exclude both side bars", () => {
  const point = (x, y) => framePoint(rect, 480, 960, x, y);
  assert.deepEqual(point(165, 182), { x: 0.5, y: 0.5, width: 480, height: 960 });
  assert.deepEqual(point(90, 32), { x: 0, y: 0, width: 480, height: 960 });
  assert.equal(point(89, 32), null);
  assert.equal(point(240, 32), null);
  assert.equal(point(90, 332), null);
});

test("landscape taps account for letterboxing, offsets and fractional CSS pixels", () => {
  const point = (x, y) => framePoint(rect, 1920, 960, x, y);
  assert.deepEqual(point(90, 219.5), { x: 0.25, y: 0.75, width: 1920, height: 960 });
  assert.equal(point(165, 106), null);
  assert.equal(point(165, 257), null);
  assert.equal(point(NaN, 182), null);
});

test("proposal targets follow the phone pixels, not the padded preview or the window", () => {
  assert.deepEqual(proposalMarker({ kind: "tap", x: 0.25, y: 0.5 }, 480, 1056),
    { x: 120, y: 528, tip: null });
  assert.equal(proposalMarker({ kind: "key", key: "home" }, 480, 1056), null);
  const back = proposalMarker(buttonAction("swipe_back"), 1056, 480);
  assert.equal(back.x, 0);
  assert.equal(back.tip.angle, 0);
  assert.equal(back.tip.x, 1056 * 0.8);
  const diagonal = { kind: "swipe", x: 0.25, y: 0.75, to_x: 0.75, to_y: 0.5 };
  assert.deepEqual(proposalMarker(diagonal, 480, 960),
    { x: 120, y: 720, tip: { x: 360, y: 480, angle: -45 } });
});

const pointer = (clientX, clientY, timeStamp = 0) => ({ clientX, clientY, timeStamp });

test("small pointer jitter taps, but a drag returning to its origin does not tap", () => {
  const action = (end, dragged = false) => gestureAction(rect, 480, 960, pointer(162, 178), end, dragged);
  assert.deepEqual(action(pointer(165, 182)), { kind: "tap", x: 0.5, y: 0.5 });
  assert.equal(action(pointer(165, 182), true), null);
  assert.equal(action(pointer(168, 178)).kind, "swipe");
  assert.equal(gestureAction(rect, 480, 960, pointer(90, 175), pointer(89, 175), false), null);
});

test("edge swipes use the image, exclude padding and finish inside the last pixel", () => {
  const swipe = (from, to) => gestureAction(rect, 480, 960, from, to, true);
  assert.equal(swipe(pointer(89, 182), pointer(200, 182)), null);
  assert.equal(swipe(pointer(92, 182), pointer(0, 182)), null);
  assert.deepEqual(swipe(pointer(90, 182, 25), pointer(210, 182, 345.4)), {
    kind: "swipe", x: 0, y: 0.5, to_x: 0.8, to_y: 0.5, duration_ms: 320,
  });
  const last = swipe(pointer(165, 182), pointer(900, 600, 3000));
  assert.equal(Math.floor(last.to_x * 480), 479);
  assert.equal(Math.floor(last.to_y * 960), 959);
  assert.equal(last.duration_ms, 1500);
  assert.deepEqual(swipe(pointer(165, 182), pointer(0, 0, 25)), {
    kind: "swipe", x: 0.5, y: 0.5, to_x: 0, to_y: 0, duration_ms: 80,
  });
  assert.deepEqual(gestureAction(rect, 1920, 960, pointer(90, 219.5), pointer(90, 1), true), {
    kind: "swipe", x: 0.25, y: 0.75, to_x: 0.25, to_y: 0, duration_ms: 80,
  });
});

const android = { id: "phone", platform: "android", status: "online" };
const ios = { id: "ios", platform: "ios", status: "online" };
const snapshot = {
  phase: "preview_only",
  cloud_active: false,
  devices: [android, ios],
  active_device: ios,
  selected_device: android.id,
};

test("Stop and Escape cancel AI without disconnecting, including during setup", () => {
  assert.equal(stopCommand(snapshot), "disconnect_device");
  assert.equal(stopCommand(snapshot, true), "stop_ai", "oMLX works without a cloud peer");
  assert.equal(stopCommand(snapshot, false), "disconnect_device");
  assert.equal(stopCommand({ ...snapshot, phase: "connecting" }), "disconnect_device");
  for (const phase of ["connecting", "streaming", "controlling", "reconnecting"]) {
    assert.equal(stopCommand({ ...snapshot, phase, cloud_active: true }), "stop_ai");
  }
});

test("oMLX downloads and runtime setup are separate from selecting a model", () => {
  const model = { id: "mlx-community/phone", installed: false };
  const selected = { provider: "omlx", model: model.id };
  const catalog = { supported: true, runtime_ready: false, download: null };
  assert.equal(modelAction(catalog, model), "download");
  assert.equal(modelAction(catalog, model, selected), "download", "missing local files need a download");
  model.installed = true;
  assert.equal(modelAction(catalog, model), "prepare");
  catalog.runtime_ready = true;
  for (const stage of ["runtime", "installing", "weights", "checking"]) {
    catalog.download = { id: model.id, stage };
    assert.equal(modelAction(catalog, model), "cancel");
  }
  catalog.download = null;
  assert.equal(modelAction(catalog, model, { provider: "skydive" }), "use");
  assert.equal(modelAction(catalog, model, selected), "active");
  assert.equal(modelAction(catalog, { ...model, id: "mlx-community/other" }, selected), "use");
  assert.equal(modelSize(7_073_000_000), "7.07 GB");
});

test("runtime progress uses the runtime size and installation stays indeterminate", () => {
  assert.equal(downloadPercent({ stage: "runtime", bytes: 250, total: 400 }), 62);
  assert.equal(downloadPercent({ stage: "runtime", bytes: 250, total: 0 }), null);
  assert.equal(downloadPercent({ stage: "installing", bytes: 400, total: 400 }), null);
  assert.equal(downloadPercent({ stage: "weights", bytes: 1280, total: 5120 }), 25);
  assert.equal(downloadPercent({ stage: "checking", bytes: 5120, total: 5120 }), null);
});

test("desktop fixtures distinguish local preview, sign-in and active AI in every locale", () => {
  const path = new URL("./ui/src/lib/rust-preview-fixture.json", import.meta.url);
  const { catalogs, scenarios } = JSON.parse(readFileSync(path, "utf8"));
  for (const [lang, { messages }] of Object.entries(catalogs)) {
    const { local, signed_out_preview, connecting_cloud, voice, acting, connected, preview_only } = scenarios[lang];
    assert.equal(local.snapshot.auth.signed_in, true);
    assert.equal(local.snapshot.cloud_active, false);
    assert.equal(local.view.composer.can_type, true);
    assert.equal(local.view.composer.voice_disabled, false);
    assert.equal(local.view.composer.mic_disabled, false);
    assert.equal(local.view.notice, null);
    assert.equal(local.view.session.preview_action_command, null);
    assert.equal(local.view.stage.badge, messages["stage.badge.preview"]);
    assert.ok(messages["composer.quickTitle"]);
    assert.notEqual(messages["composer.stop"], messages["composer.disconnect"]);
    assert.equal(signed_out_preview.view.composer.can_type, false);
    assert.equal(signed_out_preview.view.session.preview_action_command, "start_oauth");
    assert.equal(preview_only.view.notice.action_command, null);
    for (const active of [connecting_cloud, voice, acting, connected]) {
      assert.equal(stopCommand(active.snapshot), "stop_ai");
      assert.equal(active.view.composer.mic_disabled, true);
      assert.ok(tapTarget(active.snapshot, true));
    }
  }
});

test("cloud setup preserves local gestures, recording and Android installs on the active phone", () => {
  for (const device of [android, ios]) {
    const pending = { ...snapshot, active_device: device, phase: "connecting", cloud_active: true };
    assert.equal(tapTarget(pending, true), device.id);
    assert.equal(recordingControls(pending, true).deviceId, device.id);
    assert.equal(apkTarget(pending), device === android ? android : undefined);
    assert.equal(tapTarget(pending, false), null);
    assert.equal(recordingControls({ ...pending, private_input: "stopping" }, true), null);
  }
});

test("physical buttons match each transport and iOS back is a left-edge swipe", () => {
  assert.deepEqual(phoneButtons(android), ["back", "home", "recents", "volume_up", "volume_down", "power"]);
  assert.deepEqual(phoneButtons(ios), ["swipe_back", "home", "volume_up", "volume_down", "lock"]);
  assert.deepEqual(phoneButtons({ ...ios, is_simulator: true }), ["swipe_back", "home", "lock"]);
  for (const key of [...phoneButtons(android), "lock"]) {
    assert.deepEqual(buttonAction(key), { kind: "key", key });
  }
  const back = buttonAction("swipe_back");
  assert.equal(back.kind, "swipe");
  assert.equal(back.x, 0);
  assert.equal(back.y, back.to_y);
  assert.ok(back.to_x > 0.5 && back.to_x < 1);
});

test("taps require a frame and use the live preview, even when signed out", () => {
  assert.equal(tapTarget(snapshot, true), ios.id);
  assert.equal(tapTarget({ ...snapshot, phase: "streaming", active_device: android }, true), android.id);
  assert.equal(tapTarget(snapshot, false), null);
  assert.equal(tapTarget({ ...snapshot, active_device: null }, true), null);
  for (const phase of ["connecting", "reconnecting", "idle", "error"]) {
    assert.equal(tapTarget({ ...snapshot, phase }, true), null);
  }
});

test("recording needs a visible live target and follows the active phone", () => {
  for (const phase of ["preview_only", "streaming", "controlling"]) {
    assert.equal(recordingControls({ ...snapshot, phase }, true).deviceId, ios.id);
    assert.equal(recordingControls({ ...snapshot, phase, active_device: android }, true).deviceId, android.id);
  }
  assert.equal(recordingControls(snapshot, false), null);
  assert.equal(recordingControls({ ...snapshot, active_device: null }, true), null);
  assert.equal(recordingControls({ ...snapshot, phase: "reconnecting" }, true), null);
  assert.equal(recordingControls({ ...snapshot, private_input: "ready" }, true), null);
});

test("stop and saved recordings survive loss of stream, but stay hidden in private mode", () => {
  for (const phase of ["recording", "saving", "saved", "failed"]) {
    const recording = { phase, started_at_ms: 10, name: "example" };
    const active = { ...snapshot, recording };
    const idle = { ...active, phase: "idle", active_device: null };
    assert.deepEqual(recordingControls(idle, false), { recording, deviceId: null });
    const busy = phase === "recording" || phase === "saving";
    assert.equal(recordingControls(active, true).deviceId, busy ? null : ios.id);
    assert.equal(recordingControls({ ...active, private_input: "stopping" }, true), null);
  }
});

test("recording time tracks elapsed seconds without wrapping after an hour", () => {
  assert.equal(recordingTime(-1), "00:00");
  assert.equal(recordingTime(59_999), "00:59");
  assert.equal(recordingTime(60_000), "01:00");
  assert.equal(recordingTime(3_600_000), "01:00:00");
  assert.equal(recordingTime(36_123_400), "10:02:03");
});

test("APK installs require the same selected, online Android throughout the drag", () => {
  const idle = { ...snapshot, active_device: null };
  assert.equal(apkTarget(snapshot), undefined);
  assert.equal(apkTarget(idle), android);
  assert.equal(apkTarget({ ...idle, selected_device: null }), undefined);
  assert.equal(apkTarget({ ...idle, devices: [{ ...android, status: "unauthorized" }] }), undefined);
  assert.equal(apkDropError(["/tmp/a b.APK"], android.id, android.id, false), null);
  assert.equal(apkDropError(["a.apk"], "b", android.id, false), "errors.apk_target");
  assert.equal(apkDropError(["a.apk"], undefined, undefined, false), "errors.apk_target");
  assert.equal(apkDropError(["a.apk"], android.id, android.id, true), "errors.apk_installing");
  for (const paths of [[], ["a.apk.zip"], ["a.apk", "b.apk"]]) {
    assert.equal(apkDropError(paths, android.id, android.id, false), "errors.apk_invalid");
  }
});

test("privacy binds to the active USB device and prevents taps and file drops", () => {
  const android = { id: "phone", platform: "android", connection: "usb", status: "online" };
  const ios = { ...android, id: "other", platform: "ios" };
  const snap = { devices: [android, ios], selected_device: ios.id, active_device: android, phase: "streaming" };
  assert.equal(privacyTarget(snap), android.id);
  assert.equal(privacyTarget({ ...snap, active_device: null }), ios.id);
  for (const change of [{ connection: "wireless" }, { is_simulator: true }, { status: "offline" }]) {
    assert.equal(privacyTarget({ ...snap, active_device: { ...android, ...change } }), null);
  }
  for (const private_input of ["stopping", "ready", "entering", "failed", "sent"]) {
    const state = { ...snap, private_input };
    assert.equal(privacyTarget(state), null);
    assert.equal(tapTarget(state, true), null);
    assert.equal(apkTarget(state), undefined);
  }
});
