use std::net::TcpStream;
// 记数、计时，与下面显示数据代码相关
// use std::time::{Duration, Instant};

use v4l::io::traits::CaptureStream;
use v4l::buffer::Type;
use v4l::video::Capture;
use net_frame::{FrameHeader, FramePacket};

fn main() -> anyhow::Result<()> {
    // 1. 连接到接收端（可以先本地测试）
    let server_addr = "127.0.0.0:5555"; // 改成对应 IP
    println!("Connecting to receiver at {}", server_addr);
    let mut stream = TcpStream::connect(server_addr)?;
        // 设置 TCP_NODELAY 以减少延迟
    stream.set_nodelay(true)?;
    println!("Connected to receiver ✅");

    // 2. 打开摄像头设备
    let mut dev = v4l::Device::new(1)?;
    let fmt = dev.format()?;
    println!("Camera format: {:?}", fmt);

    // 3. 建立内存映射流（这里使用V4L2）
    let mut stream_v4l = v4l::io::mmap::Stream::with_buffers(&mut dev, Type::VideoCapture, 2)?;

    // 记数、计时，与下面显示数据代码相关
    // let mut frame_count = 0;
    // let mut last_fps_time = Instant::now();

    // 4. 循环采集帧并发送
    loop {
        let (buf, _meta) = stream_v4l.next()?;
        let size = buf.len() as u32;

        let header = FrameHeader {
            width: fmt.width,
            height: fmt.height,
            size,
            fourcc: fmt.fourcc.repr,
        };

        let packet = FramePacket {
            header,
            payload: buf.to_vec(), // 简单复制，后续可零拷贝优化
        };

        // === 发送到接收端 ===
        packet.write_to_stream(&mut stream)?;

        // 如果需要查看对应格式，帧率，大小，取消以下注释
        /*
        frame_count += 1;
        if frame_count % 30 == 0 {
            let elapsed = last_fps_time.elapsed().as_secs_f64();
            println!(
                "Sent {} frames, {:.2} FPS, size {} KB",
                frame_count,
                30.0 / elapsed,
                size as f32 / 1024.0
            );
            last_fps_time = Instant::now();
        }
         */
        

    }
}
