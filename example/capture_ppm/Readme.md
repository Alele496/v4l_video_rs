# capture_ppm

本项目基于 Rust 语言，使用 V4L2 (Video4Linux2) 接口实现摄像头单帧采集，并将采集到的图像保存为 PPM 格式文件。适用于 Linux 环境下的图像采集、处理和测试。

## 功能特点

- 通过 V4L2 采集摄像头单帧图像
- 支持 YUYV 到 RGB 格式转换
- 图像保存为 PPM 文件，方便后续处理和查看
- 代码结构清晰，易于扩展

## 目录结构

```scss
example/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── main.rs
```



## 使用方法

1. **安装 Rust 工具链**
   推荐使用 [rustup](vscode-file://vscode-app/e:/vscode/Microsoft VS Code/resources/app/out/vs/code/electron-browser/workbench/workbench.html) 安装。

2. **编译项目**

   ```bash
   cd example
   cargo build --release
   ```

   

3. **运行采集程序**

   ```bash
   cargo run --release
   ```

   运行后会自动采集摄像头单帧图像并保存为 `images.ppm` 文件。

## 依赖说明

- [v4l](vscode-file://vscode-app/e:/vscode/Microsoft VS Code/resources/app/out/vs/code/electron-browser/workbench/workbench.html)
- 其他依赖请参考 Cargo.toml

## 代码说明

- [yuyv_to_rgb](vscode-file://vscode-app/e:/vscode/Microsoft VS Code/resources/app/out/vs/code/electron-browser/workbench/workbench.html)：YUYV 格式到 RGB 格式转换函数
- `main.rs`：主程序入口，负责采集和保存图像

## PPM 文件格式说明

PPM (Portable Pixmap) 是一种简单的图像文件格式，便于调试和查看原始像素数据。可使用如 `GIMP`、`ImageMagick` 等工具打开。

## 许可证

本项目采用 MIT 许可证，欢迎自由使用和修改。