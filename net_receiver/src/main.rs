use std::net::{TcpListener, TcpStream};

use minifb::{Window, WindowOptions};

use std::time::Instant;
use net_frame::FramePacket;
// 使用自己的图像转换库/net_recevier/src/lib.rs
use images_conversion_lib::yuyv_to_rgb32_inplace;

fn main() -> anyhow::Result<()> {
    let addr = "0.0.0.0:5555";
    println!("Receiver listening on {}", addr);

    // 监听传入连接
    let listener = TcpListener::bind(addr)?;
    // 接受连接并处理
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                // 处理客户端连接
                handle_client(s)?;
            }
            Err(e) => eprintln!("Connection failed: {:?}", e),
        }
    }

    Ok(())
}


/// 处理一条客户端连接（即视频发送端）
fn handle_client(mut stream: TcpStream) -> anyhow::Result<()> {
    // 连接建立后打印信息
    println!(" Receiver: connection established from {}", stream.peer_addr()?);

    // 用于显示视频的窗口
    let mut window: Option<Window> = None;
    let mut frame_count = 0;
    let mut last_fps = Instant::now();

    // 循环接收并显示视频帧
    loop {
        // 读取一帧数据
        let packet = match FramePacket::read_from_stream(&mut stream) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Stream closed or error: {:?}", e);
                break;
            }
        };

        // 根据格式转换为 RGB32 用于显示
        let h = &packet.header;
        let mut display_buf = vec![0u32; (h.width * h.height) as usize];

        // 根据不同的四字符格式进行处理
        match &h.fourcc {
            b"YUYV" => {
                yuyv_to_rgb32_inplace(&packet.payload, &mut display_buf);
            }
            // 额外添加对 MJPG 格式的支持
            b"MJPG" => {
                // MJPEG（JPEG压缩）格式
                if let Ok(img) = image::load_from_memory_with_format(&packet.payload, image::ImageFormat::Jpeg) {
                    // 转为 RGB8 再转换为 RGB32
                    let rgb = img.to_rgb8();
                    // pixels() 返回 &[u8]
                    let pixels = rgb.into_raw();
                    // 填充 display_buf
                    for i in 0..(h.width * h.height) as usize {
                        let r = pixels[3 * i] as u32;
                        let g = pixels[3 * i + 1] as u32;
                        let b = pixels[3 * i + 2] as u32;
                        display_buf[i] = (r << 16) | (g << 8) | b;
                    }
                }
            }
            _ => {
                eprintln!("Unsupported format {:?}", std::str::from_utf8(&h.fourcc));
                continue;
            }
        }

        // 初始化窗口（仅第一次）
        if window.is_none() {
            // 创建窗口
            let w = Window::new(
                "Rust Video Receiver",
                h.width as usize,
                h.height as usize,
                WindowOptions {
                    resize: false,
                    scale: minifb::Scale::X1,
                    ..WindowOptions::default()
                },
            )?;
            // 保存窗口句柄
            window = Some(w);
        }

        // 显示图像
        if let Some(w) = window.as_mut() {
            if !w.is_open() {
                println!("Window closed, stopping receiver");
                break;
            }
            // 更新窗口内容
            w.update_with_buffer(&display_buf, h.width as usize, h.height as usize)?;
        }

        frame_count += 1;
        if frame_count % 30 == 0 {
            let elapsed = last_fps.elapsed().as_secs_f64();
            println!("FPS: {:.2}", 30.0 / elapsed);
            last_fps = Instant::now();
        }
    }

    Ok(())
}