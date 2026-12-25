# 在 Mac 上通过 USB 连接 iPhone

**已在 iPhone 12（iOS 17.6.1）上验证 USB 画面采集和本地单击反馈。** 每次控制一台 iPhone。Mac 通过 CoreMediaIO 和 AVFoundation 读取手机屏幕，用 VideoToolbox 硬件编码 H.264。WebDriverAgent（WDA）通过 XCTest 执行触摸操作。无需打开 QuickTime Player 或「iPhone 镜像」。

| 目标 | 需要的条件 |
| --- | --- |
| 本地测帧率或在未登录的桌面端预览 | USB 数据线、已解锁且信任这台 Mac 的 iPhone、macOS 相机权限，以及可发现设备的 `devicectl`、`cfgutil` 或 `idevice_id` |
| 通过语音或文字控制手机 | 另需在同一台 iPhone 上运行签名的 WDA，并登录有 Skydive 权限的账号 |

## 1. 先检查画面

从 [本仓库最新构建](https://github.com/AtarisMio/skyphone/releases/latest) 下载对应芯片的 macOS CLI，解压后进入包含 `skyphone` 的目录。若没有 Xcode 的 `devicectl` 或 Apple Configurator 的 `cfgutil`，可用 `brew install libimobiledevice` 安装 `idevice_id` 供 CLI 发现设备。

<details>
<summary>从源码编译 macOS CLI</summary>

准备好 Xcode 和 Rust，在仓库根目录执行以下命令。

```bash
brew install opus pkg-config
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
export CMAKE_POLICY_VERSION_MINIMUM=3.5
cargo build --locked --release --features ios
cd target/release
```

</details>

先列出设备，将 `YOUR_UDID` 换成目标 iPhone 的真机标识。首次运行时，请允许终端或桌面 App 使用「相机」。这是 macOS 对视频采集的权限提示，程序读取的是手机屏幕。

```bash
./skyphone devices --platform ios
UDID='YOUR_UDID'
./skyphone run --ios --device "$UDID" --ios-video usb --dry-run --dry-run-secs 10
```

这一步无需 WDA 或登录。示例测量 10 秒，省略 `--dry-run-secs` 时默认测量 3 秒。检查 JSON 中的 `source` 是否为 `usb_videotoolbox`、`frames` 和 `fps` 是否大于零。USB 模式中 `avg_capture_ms` 包含等待已编码帧的时间，`avg_encode_ms` 为 0 表示 Rust 端没有再次编码。这个命令只测视频，无法测量点击延迟。

找不到画面时，检查数据线、设备信任状态和相机权限，关闭占用手机画面的其他程序。若 macOS 隐藏了设备标识，请只连接目标 iPhone。

## 2. 启用操作

1. 在 Xcode 中完成真机配对。在 iPhone 上开启开发者模式和「启用 UI 自动化」。用自己的开发团队签名并在目标 iPhone 上运行 `WebDriverAgentRunner` 测试，保持手机解锁。可参考 [Appium 真机配置](https://appium.github.io/appium-xcuitest-driver/latest/getting-started/device-setup/)。
2. 确认 Mac 能访问**同一台设备**上的 WDA。若已有转发就沿用它。否则可用 `brew install libusbmuxd` 安装 `iproxy`，在另一个终端运行 `iproxy -u YOUR_UDID 8100:8100` 并保持该进程运行。将 `YOUR_UDID` 替换为同一台手机的标识。端口转发只负责访问已启动的 WDA。
3. 在原终端检查 `/status`，确认 WDA 就绪后启动会话。在线会话会向云端发送屏幕画面，使用语音时还会发送麦克风音频。

```bash
curl -fsS http://127.0.0.1:8100/status
./skyphone login
./skyphone run --ios --device "$UDID" --ios-video usb \
  --wda-url http://127.0.0.1:8100 --text "打开设置并向下滚动" --once
```

改用 `--voice` 替换 `--text "打开设置并向下滚动" --once` 即可使用 Mac 麦克风。按 `Ctrl+C` 停止会话。

## 3. 选择画面来源

- `--ios-video usb` 直接采集有线真机，默认目标为 30 fps。控制只需 WDA 的 HTTP 端口，默认 `8100`。
- `--ios-video wda` 保留 WDA MJPEG 和 OpenH264，默认目标为 15 fps，适用于模拟器或无法直采的真机。真机用 `iproxy` 时可将转发命令换成 `iproxy -u YOUR_UDID 8100:8100 9100:9100`。MJPEG 不可用时会尝试逐张截图。两种模式的默认目标码率均为 2 Mbps。
- CLI 参数优先于环境变量 `SKYPHONE_IOS_VIDEO=usb` 或 `SKYPHONE_IOS_VIDEO=wda`。桌面端也读取这个变量。两者都未指定时，macOS 上检测为有线的真机在 WDA 地址为本机且未设置 `SKYPHONE_WDA_MJPEG_URL` 时默认走 USB，其余情况走 WDA。直采失败时可手动指定 `wda` 重试。
- 可用 `--wda-url` 或 `SKYPHONE_WDA_URL` 指定控制地址。WDA 视频默认使用同一主机的 HTTP 端口加 1000，另有转发时用 `SKYPHONE_WDA_MJPEG_URL` 指定实际的 MJPEG 地址。

## 4. iPhone 12 真机对比

在同一台 M3 Pro Mac 和 iPhone 12（iOS 17.6.1）上，对比原版 `7465993` 与本分支 `7ac42f0`。四种配置按正序和倒序各跑一轮，均为 2 Mbps 目标码率。预热后先播放约 6 秒动画，再点击 12 次，每种配置共 24 次竖屏单击。

| 版本与视频来源 | 目标 fps | 输出分辨率 | 实测 fps | 点击反馈 P50 | 点击反馈 P95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 原版 WDA（默认） | 15 | 464×1008 | 14.49 | 520 ms | 786 ms |
| 原版 WDA | 30 | 464×1008 | 24.65 | 519 ms | 739 ms |
| 本分支 WDA | 30 | 464×1008 | 24.55 | 277 ms | 381 ms |
| 本分支 USB（默认） | 30 | 480×1056 | 29.99 | 262 ms | 387 ms |

测试构建在 Mac 开始处理点击时计时。两版都按住 60 ms 后松开，测试应用在松开时切换背景颜色。Mac 收到变色画面的首个 H.264 视频包时停止计时。共分析 4,099 帧，96 次点击均匹配到变色。该结果未包含云端推理、网络传输或最终显示渲染，也未测量连续滑动。

同设 30 fps 时，USB 直采的输出帧率更高。两版同用 WDA 采集时，点击反馈中位数也从 519 ms 降至 277 ms。本分支复用 WDA 会话，屏幕方向不变时省去每批指令前的屏幕参数查询。每组只有 24 次点击，P95 易受少数慢点击影响。
