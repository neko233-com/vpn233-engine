# vpn233-engine

VPN233 的独立代理内核。它把 [clash-rs](https://github.com/Watfaq/clash-rs) 作为
`clash-lib` 库依赖，自己只负责 VPN233 的运行入口、参数、日志与 Windows 打包。

- 进程名：`vpn233-engine`
- 配置：兼容 mihomo/clash YAML；启动时启用 `--compatibility`
- 控制器：默认沿用 mihomo 的 `external-controller` / `secret`
- 构建：
  ```powershell
  cargo build --release
  ```
- Windows 静态 CRT；Linux 使用 `x86_64-unknown-linux-musl`。

## 许可证

本项目使用 Apache-2.0。核心库来自 clash-rs（Apache-2.0），其版权与 NOTICE
保留在依赖的许可证文件中。
