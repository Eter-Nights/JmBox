# JmBox

Jmcomic 第三方客户端，Windows 与 Android 共用一套界面。

技术栈：Tauri 2（Rust）+ Vue 3 + TypeScript，Vite + Tailwind CSS v4。

## 功能

- 浏览：首页推荐、发现（分类 / 连载 / 每周）、关键词搜索
- 详情与阅读：专辑信息、章节列表、评论、竖排阅读与进度保存
- 本地：书架、阅读历史、搜索历史、图片缓存
- 账号：登录 / 登出、每日签到
- 设置：主题、接口线路、图片源、缓存管理
- 关于：版本信息、项目地址、检查更新

## 环境要求

- Bun ≥ 1.4
- Rust stable ≥ 1.85
- Windows：MSVC 生成工具（C++ 桌面开发）、WebView2 Runtime
- Android：JDK 17、Android SDK（platform 37）、NDK `28.2.13676358`，并安装 Rust 目标 `aarch64-linux-android`

## 编译

```bash
bun install            # 安装依赖
bun run tauri dev      # 开发调试（桌面）
bun run tauri build    # Windows exe
bun run android:build  # Android APK（aarch64）
```

- Windows 产物：`src-tauri/target/release/jmbox.exe`
- Android 产物：`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`

Android 发布包需要签名，在 `src-tauri/gen/android/keystore.properties` 中配置（已被 `.gitignore` 忽略）。
