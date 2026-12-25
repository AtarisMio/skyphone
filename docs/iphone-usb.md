# 在 Mac 上通过 USB 连接 iPhone

**实验功能，尚未在 iPhone 真机上完成端到端验证。** 一次选择一台设备。Mac 通过 CoreMediaIO 和 AVFoundation 读取手机屏幕，用 VideoToolbox 硬件编码 H.264。无需打开 QuickTime Player 或「iPhone 镜像」。

| 目标 | 需要的条件 |
| --- | --- |
| 本地测帧率或在未登录的桌面端预览 | USB 数据线、已解锁且信任这台 Mac 的 iPhone、macOS 相机权限 |
| 通过语音或文字控制手机 | 另需在同一台 iPhone 上运行签名的 WebDriverAgent（WDA），并登录有 Skydive 权限的账号 |

## 1. 先检查画面

使用含本次改动的构建。自行编译时，准备好 Xcode、Rust、`opus` 和 `pkg-config`，在仓库根目录执行以下命令。

```bash
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios
./target/release/skyphone devices --platform ios
```

把下方的 `YOUR_UDID` 换成上一步列出的真机标识。首次运行时，请允许终端或桌面 App 使用「相机」。这是 macOS 对视频采集的权限提示，程序读取的是手机屏幕。

```bash
UDID='YOUR_UDID'
./target/release/skyphone run --ios --device "$UDID" --ios-video usb --dry-run
```

这一步无需 WDA 或登录。CLI 默认测量 3 秒并打印 JSON，查看 `source` 是否为 `usb_videotoolbox`、`frames` 和 `fps` 是否大于零。用 `--dry-run-secs 10` 可延长采样时间。USB 模式中 `avg_capture_ms` 包含等待已编码帧的时间，`avg_encode_ms` 为 0 表示 Rust 端没有再次编码。测量结果无法反映点击延迟。

找不到画面时，检查数据线、设备信任状态和相机权限，关闭占用手机画面的其他程序。若 macOS 隐藏了设备标识，请只连接目标 iPhone。

## 2. 启用操作

1. 在 Xcode 中完成真机配对。在 iPhone 上开启开发者模式和「启用 UI 自动化」。用自己的开发团队签名并在目标 iPhone 上运行 `WebDriverAgentRunner` 测试，保持手机解锁。可参考 [Appium 真机配置](https://appium.github.io/appium-xcuitest-driver/latest/getting-started/device-setup/)。
2. 确认 Mac 能访问**同一台设备**上的 WDA。若已有转发就沿用它。若用 `iproxy`，可在另一个终端运行 `iproxy -u YOUR_UDID 8100:8100` 并保持该进程运行。替换其中的设备标识。端口转发只负责访问已启动的 WDA。
3. 在原终端检查 `/status`，确认 WDA 就绪后启动会话。在线会话会向云端发送屏幕画面，使用语音时还会发送麦克风音频。

```bash
curl -fsS http://127.0.0.1:8100/status
./target/release/skyphone login
./target/release/skyphone run --ios --device "$UDID" --ios-video usb \
  --wda-url http://127.0.0.1:8100 --text "打开设置并向下滚动" --once
```

改用 `--voice` 替换 `--text "打开设置并向下滚动" --once` 即可使用 Mac 麦克风。按 `Ctrl+C` 停止会话。

## 3. 选择画面来源

- `--ios-video usb` 直接采集有线真机，默认目标为 30 fps。控制只需 WDA 的 HTTP 端口，默认 `8100`。
- `--ios-video wda` 保留 WDA MJPEG 和 OpenH264，默认目标为 15 fps，适用于模拟器或无法直采的真机。真机用 `iproxy` 时可将转发命令换成 `iproxy -u YOUR_UDID 8100:8100 9100:9100`。MJPEG 不可用时会尝试逐张截图。两种模式的默认目标码率均为 2 Mbps。
- CLI 参数优先于环境变量 `SKYPHONE_IOS_VIDEO=usb` 或 `SKYPHONE_IOS_VIDEO=wda`。桌面端也读取这个变量。两者都未指定时，macOS 上检测为有线的真机在 WDA 地址为本机且未设置 `SKYPHONE_WDA_MJPEG_URL` 时默认走 USB，其余情况走 WDA。直采失败时可手动指定 `wda` 重试。
- 可用 `--wda-url` 或 `SKYPHONE_WDA_URL` 指定控制地址。WDA 视频默认使用同一主机的 HTTP 端口加 1000，另有转发时用 `SKYPHONE_WDA_MJPEG_URL` 指定实际的 MJPEG 地址。
