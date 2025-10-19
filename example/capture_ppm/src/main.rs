// example/src/main.rs
// 一个简单的示例程序，演示如何使用 v4l2-rs 捕获摄像头帧并保存为ppm图像文件。
use v4l::prelude::*;
use v4l::video::Capture;
use v4l::buffer::Type;
use v4l::io::traits::CaptureStream;

use std::fs::File;
use std::io::Write;
// 调用lib.rs 中的 yuyv_to_rgb 函数
use capture_lib::yuyv_to_rgb;


fn main() -> anyhow::Result<()> {
    // 打开第一个摄像头设备： 0代表是/dev/video0
    let mut dev = Device::new(0)?;
    let format = dev.format()?;     // 获取当前摄像头格式
    println!("Camera format: {:?}", format);

    // 创建内存映射的帧缓冲流
    let mut stream = MmapStream::with_buffers(&mut dev, Type::VideoCapture, 4)?;

    // 抓取一帧
    let (data, _metadata) = stream.next()?;
    println!("Captured {} bytes", data.len());

    // 由于大多数摄像头输出 YUYV 格式，我们手动转换成 RGB
    let rgb_data = yuyv_to_rgb(&data, format.width, format.height);

    // 保存为 PPM 图像，方便用 feh 或 eog 打开查看
    let mut file = File::create("images.ppm")?;
    // P6（ppm）格式，255颜色最大值
    write!(file, "P6\n{} {}\n255\n", format.width, format.height)?;
    file.write_all(&rgb_data)?;
    println!("Saved images.ppm");

    Ok(())
}