
///  YUYV -> RGB 转换 (u32格式用于图像转换，视频流输出)
pub fn yuyv_to_rgb32_inplace(yuyv: &[u8], out: &mut [u32]) {
    // C1, C2, C3, C4 是 YUV 转 RGB 的常数
    // 参考公式：https://en.wikipedia.org/wiki/YUV#Y%E2%80%B2UV444_to_RGB888_conversion
    const C1: i32 = 359;
    const C2: i32 = 88;
    const C3: i32 = 183;
    const C4: i32 = 454;

    // 每4个字节 YUYV -> 2个像素 RGB32
    let mut i = 0usize;
    for chunk in yuyv.chunks_exact(4) {
        let y0 = chunk[0] as i32;
        let u = chunk[1] as i32 - 128;
        let y1 = chunk[2] as i32;
        let v = chunk[3] as i32 - 128;

        // 计算 R, G, B 分量的增量
        let r_add = C1 * v;
        let g_add = -C2 * u - C3 * v;
        let b_add = C4 * u;

        // 像素 = 左移8 + 增量，然后右移8位
        let r0 = ((y0 << 8) + r_add) >> 8;
        let g0 = ((y0 << 8) + g_add) >> 8;
        let b0 = ((y0 << 8) + b_add) >> 8;
        let r1 = ((y1 << 8) + r_add) >> 8;
        let g1 = ((y1 << 8) + g_add) >> 8;
        let b1 = ((y1 << 8) + b_add) >> 8;

        // 存储为 RGB32 格式
        // 注意：这里没有处理溢出，简单地截断到0-255范围
        // clamp 函数用于限制值的范围
        out[i] = ((r0.clamp(0, 255) as u32) << 16)
            | ((g0.clamp(0, 255) as u32) << 8)
            | (b0.clamp(0, 255) as u32);
        out[i + 1] = ((r1.clamp(0, 255) as u32) << 16)
            | ((g1.clamp(0, 255) as u32) << 8)
            | (b1.clamp(0, 255) as u32);
        // 下一个像素对
        i += 2;
    }
}