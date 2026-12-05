use crate::display::commands::{WIDTH,HEIGHT};

const BUFFER_SIZE: usize = (WIDTH / 8 * HEIGHT) as usize;
const WHITE_BYTE: u8 = 0xFF;
struct FrameBuffer{
    bytes: [u8; 50 * 300]
}

impl FrameBuffer{
    pub fn new() -> Self{
        Self {
            bytes: [0xFF; BUFFER_SIZE]
        }
    }

    pub fn clear(&mut self){
        self.bytes.fill(WHITE_BYTE);
    }

    pub fn as_bytes(&self) -> &[u8]{
        &self.bytes
    }
}