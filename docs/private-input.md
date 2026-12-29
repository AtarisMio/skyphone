# Mac 上的隐私输入

适用于带有「隐私输入」按钮的 Skyphone 桌面版和通过 USB 连接的真机。此功能仍在测试。请先用无关紧要的测试字符串确认设备兼容性。旧版 Skyphone、其他投屏工具和独立运行的自动化程序需要先退出。

## 怎么用

1. 选中目标手机，**在打开敏感页面前**点「隐私输入」。等到「Skyphone 已暂停采集与控制」再操作。看到「无法确认所有会话都已停止」时不要输入密码。
2. **解锁手机**时，在手机上使用生物识别或输入锁屏密码。无需打开 Mac 密码窗口。Skyphone 不会收集、保存或代输锁屏密码。
3. **登录应用或网站**时，在手机上核对应用或完整网址，点选隐藏的密码框，保持键盘和页面不变。也可以直接在手机上使用系统自动填充。
4. 需要从 Mac 输入时，点「打开安全输入窗口」。核对设备标识末四位和应用标识，在独立的 Mac 原生窗口手动输入应用密码，点「验证并输入」。不要在聊天框、语音、终端或剪贴板里提供密码。
5. 优先用 Touch ID。只有合盖且 Touch ID 在开始前不可用时才启用 [macOS 系统身份验证](https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthentication)。Mac 登录密码只在系统认证框中输入。取消或验证失败不会切换到其他方式。密码窗口失焦或输入及认证合计超过 60 秒，本次输入取消。
6. 在手机上检查填写结果并完成登录。程序只尝试填写一次，不发送回车或点击登录。目标应用本身可能自动提交。结果不明时先检查手机，避免重复输入。**离开敏感页面后**点「退出隐私模式」，再手动重连。

## 保护范围

- 桌面端先结束当前会话，停止投屏、语音和远程控制并清空预览。当前 Mac 用户下支持该机制的 Skyphone 进程通过同一把锁互斥。其他会话未释放设备时，密码入口不会开放。退出隐私模式前，无法通过当前窗口重连或拖入 APK。
- 密码窗口与 USB 发送在短生命周期的本机子进程中运行。网页界面和主进程只收到操作状态，密码不作为 Skyphone 的指令、日志、命令行参数或剪贴板内容。发送前再次核对输入焦点。取消、失败和发送完成后都保持暂停。
- 这把锁只约束配合的新版本 Skyphone。它无法撤回之前已发送的画面，也无法阻止独立的 ADB、其他录屏或辅助功能程序、拥有系统权限的 Agent、操作系统、输入法或目标应用访问数据。不要在不信任的设备上使用。
- 网页只能确认浏览器应用和密码框，无法核实域名、iframe 或页面脚本。注入期间焦点仍可能改变。对重要账号，优先在暂停状态下使用手机自带的密码管理器或通行密钥。

## 兼容性

| 设备 | 条件和限制 |
| --- | --- |
| Android | 先完成一次 USB 预览。需要本机标准 5037 端口上的 Google 签名 ADB、匹配的 scrcpy 服务端和可识别的前台隐藏密码框。打开软键盘。只接受 1 至 256 个可打印 ASCII 字符，数字密码框只接受数字。部分系统的焦点信息不完整，程序会拒绝填写。scrcpy 无法逐字确认输入结果。 |
| iPhone | 先完成 [Xcode 和开发签名配置](iphone-usb.md)。若有外部 WDA 会话，先结束它。程序启动一次性 XCTest 任务，不复用常规 WDA HTTP 输入接口。只接受前台第三方应用或 Safari 中可识别的安全文本框，输入上限为 256 个 UTF-8 字节。首次准备可能需要几分钟。 |

## Private input on Mac

Select a USB phone and choose **Private input** before opening a sensitive page. Wait for the pause confirmation. Unlock the device on the phone itself. For an app or website, focus a masked field and verify the app and full web address on your phone. Skyphone can identify the browser only. Choose **Open secure prompt**, check the device and app, type the password in the separate Mac window and approve with Touch ID. Only a closed lid and unavailable Touch ID enable macOS system authentication. Enter a Mac login password only in the system dialog.

Android requires an earlier USB preview, Google-signed ADB on port 5037, a visible keyboard and a supported masked field. Use up to 256 printable ASCII characters. iPhone requires a working Xcode signing setup and a recognized secure field in a third-party app or Safari. The limit is 256 UTF-8 bytes. Delivery is attempted once. Check the phone and leave sensitive pages before exiting private mode and reconnecting manually.

This experimental feature stops capture and control in cooperating Skyphone processes for the same Mac user. Close older builds, other screen recorders and independent agents first. The operating system, input method and destination app remain trusted. For sensitive accounts, prefer on-device autofill while paused.
