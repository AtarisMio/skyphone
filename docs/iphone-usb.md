# 在 Mac 上通过 USB 连接 iPhone

**已在 iPhone 12（iOS 17.6.1）上验证 USB 画面采集和本地单击反馈。** 每次控制一台 iPhone。Mac 通过 CoreMediaIO 和 AVFoundation 读取手机屏幕，用 VideoToolbox 硬件编码 H.264。WebDriverAgent（WDA）通过 XCTest 执行触摸操作。无需打开 QuickTime Player 或「iPhone 镜像」。

| 目标 | 需要的条件 |
| --- | --- |
| 本地测帧率或在未登录的桌面端预览 | USB 数据线、已解锁且信任这台 Mac 的 iPhone、macOS 相机权限，以及可发现设备的 `devicectl`、`cfgutil` 或 `idevice_id` |
| 通过语音或文字控制手机 | Mac 上准备好 Xcode 和 Apple Development 开发签名，iPhone 开启开发者模式，登录有 Skydive 权限的账号 |

填写登录密码前，先在 Mac 上进入[隐私输入](private-input.md)，等画面采集和远程控制停止。该功能使用单独的 XCTest 任务，需先配置好开发签名。锁屏密码只能由你在 iPhone 上输入。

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

## 2. 插线启动操控

第一次使用需要完成 Apple 的设备授权。后续可以直接插线。

1. 在 Mac 上安装完整的 Xcode 和 iOS 平台支持。在 Xcode 的账户设置里登录，确认团队有可用的 Apple Development 开发签名，并且允许在这台设备上运行测试。Mac 安装包的 Developer ID 签名只用于 macOS。
2. 给 iPhone 解锁，信任这台 Mac，在 Xcode 中完成配对。在手机「设置 → 隐私与安全性」中打开[开发者模式](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/)，按系统提示重启和确认。首次运行如有信任开发者或 UI 自动化提示，请在手机上确认。
3. 打开 Skyphone 并启用自动连接。只有一台在线设备时自动投屏，多台设备同时在线时请选目标 iPhone。即使已登录，自动连接和 USB 重连也只会在本地投屏。

**云端控制。** 发送 AI 指令、点击 AI 快捷指令或开启语音后才向 Skydive 共享手机画面。关麦或把窗口关闭到托盘后会停止采音，已提交的任务可继续执行。语音关闭且任务全部完成后，程序自动断开云连接。点 **停止 AI** 可以立即取消任务，保留本地画面和手动操作。

本地预览支持鼠标点击和拖动，松开鼠标后执行滑动。旁边的按钮可回主屏幕、调节真机音量或锁屏。「侧滑返回」从屏幕左边缘向右滑，需要当前应用支持。仅查看画面时无需 WDA，第一次操作会按需启动本机的 XCTest 控制。如果准备超过两秒，Skyphone 会提示重新操作，以免在变化后的画面上误触。

Skyphone 先显示 USB 画面，首次控制时通过本机 Xcode 构建、签名、安装并启动内置的 WebDriverAgentRunner。程序会优先使用本机已有的签名配置，缺少配置描述文件时允许 Xcode 向 Apple 请求更新。签名私钥留在 Mac 上。首次构建耗时较长，后续复用本机的增量构建缓存。

Mac 通过系统 usbmuxd 将随机的本机回环端口转发到所选设备的 `8100`，无需安装 `iproxy` 或 Appium。手机上已有可用的 WDA 时会直接复用。断开设备时关闭本次转发和由 Skyphone 启动的测试，手机上的开发签名测试程序会保留。

- **拔线或 WDA 中断**。开启自动连接时，桌面端等待原 iPhone 的 UDID 再次出现，其他手机不会接管会话。WDA 意外停止时会尝试恢复，恢复期间收到的触控操作不会重放。手动停止或切换设备可取消等待。
- **无法签名或启动**。桌面端会保留本地画面。检查手机解锁、信任、开发者模式，以及 Xcode 中的开发签名和设备注册，再点重试。若有多个可用团队，优先使用与设备和签名匹配的描述文件。仍有多个候选时，在启动应用的环境中指定 `SKYPHONE_WDA_TEAM`。
- **自管 WDA**。显式传入 `--wda-url` 或设置 `SKYPHONE_WDA_URL` 会关闭自动安装和转发。此时请自行确保地址指向同一台手机。

CLI 同样支持自动签名和启动。可用 `--voice` 代替 `--text "打开设置并向下滚动" --once` 来使用 Mac 麦克风。按 `Ctrl+C` 停止。

```bash
./skyphone login
./skyphone run --ios --device "$UDID" --ios-video usb --text "打开设置并向下滚动" --once
```

## 3. 选择画面来源

- `--ios-video usb` 直接采集有线真机，默认目标为 30 fps。自动启动的 WDA 只在手机回环地址的 `8100` 端口接收控制请求。
- `--ios-video wda` 使用自行启动的 WDA MJPEG 和 OpenH264，默认目标为 15 fps，适用于模拟器或无法直采的真机。真机用 `iproxy` 时可将转发命令换成 `iproxy -u YOUR_UDID 8100:8100 9100:9100`。MJPEG 不可用时会尝试逐张截图。两种模式的默认目标码率均为 2 Mbps。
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
