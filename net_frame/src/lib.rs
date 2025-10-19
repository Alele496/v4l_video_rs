use std::io::{self, Read, Write};

/// 视频帧头信息，用于在网络中传递元数据
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FrameHeader {
    /// 图像宽度
    pub width: u32,
    /// 图像高度
    pub height: u32,
    /// 实际数据字节大小
    pub size: u32,
    /// 颜色格式，例如 "YUYV"、"MJPG" 等
    pub fourcc: [u8; 4],
}

impl FrameHeader {
    /// 将帧头转换为字节数组（用于网络发送）
    pub fn to_bytes(&self) -> [u8; 16] {
        let mut buf = [0u8; 16];
        buf[..4].copy_from_slice(&self.width.to_le_bytes());
        buf[4..8].copy_from_slice(&self.height.to_le_bytes());
        buf[8..12].copy_from_slice(&self.size.to_le_bytes());
        buf[12..16].copy_from_slice(&self.fourcc);
        buf
    }

    /// 从网络字节数组解析帧头
    pub fn from_bytes(buf: &[u8]) -> Option<Self> {
        if buf.len() < 16 {
            return None;
        }
        let width = u32::from_le_bytes(buf[0..4].try_into().unwrap());
        let height = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        let size = u32::from_le_bytes(buf[8..12].try_into().unwrap());
        let mut fourcc = [0u8; 4];
        fourcc.copy_from_slice(&buf[12..16]);
        Some(Self { width, height, size, fourcc })
    }
}


/// 完整帧封包：包含帧头与图像数据
#[derive(Debug, Clone)]
pub struct FramePacket {
    pub header: FrameHeader,
    pub payload: Vec<u8>,
}

impl FramePacket {
    /// 将整帧写入一个可写流（这里是 TcpStream）
    pub fn write_to_stream<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writer.write_all(&self.header.to_bytes())?;
        writer.write_all(&self.payload)?;
        Ok(())
    }

    /// 从流中读取一帧（阻塞直到完整读取）
    pub fn read_from_stream<R: Read>(mut reader: R) -> io::Result<Self> {
        let mut header_buf = [0u8; 16];
        reader.read_exact(&mut header_buf)?;
        let header = FrameHeader::from_bytes(&header_buf)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid header"))?;

        let mut payload = vec![0u8; header.size as usize];
        reader.read_exact(&mut payload)?;

        Ok(Self { header, payload })
    }
}

