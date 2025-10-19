# v4l_video_rs (workspace)

基于 Rust 的 V4L2 采集示例与相关 crates 的 workspace。主要用于学习、调试和复用 V4L2 图像采集/像素格式转换代码。

快速开始
1. 安装 Rust（rustup）
2. 在仓库根目录构建：
```powershell
cd path\v4l_rust_video\v4l_video_rs
cargo build --release
```
3. 运行示例（进入具体 crate）：
```powershell
cd example\capture_ppm
cargo run --release
```

结构示例
- Cargo.toml (workspace)
- example/ (可作为子 workspace)
  - capture_ppm/ (示例可执行 crate)
- net_frame（自定义传输帧格式）
- net_sender（发送端，可运行到开发板）
- net_receiver（接受端，在主机解析显示）

许可
本项目采用 MIT 许可证（详见 LICENSE）。欢迎学习与商用复用，若转发/修改请保留版权与许可声明。
