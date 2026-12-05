pub const RESET_SETTLE_MS: u32 = 100;
pub const RESET_PULSE_MS: u32 = 2;

pub const BUSY_POLL_INTERVAL_MS: u32 = 10;
pub const BUSY_TIMEOUT_MS: u32 = 30000;

pub const SLEEP_DELAY: u32 = 200;

pub const WIDTH: u16 = 400;
pub const HEIGHT: u16 = 300;

pub const UPDATE_SEQUENCE_FULL: u8 = 0xF7;
pub const WRITE_RAM_RED: u8 = 0x26;

pub const ROW_BYTES: usize = 50;
pub const ROW_COUNT: u16 = 300;

// RAM address window (область, куда пишется картинка)
pub const SET_RAM_X_RANGE: u8 = 0x44;
pub const SET_RAM_Y_RANGE: u8 = 0x45;

// RAM address counter (с какой точки начинать писать)
pub const SET_RAM_X_COUNTER: u8 = 0x4E;
pub const SET_RAM_Y_COUNTER: u8 = 0x4F;

pub const SW_RESET: u8 = 0x12;
pub const DISPLAY_UPDATE_CONTROL: u8 = 0x21;
pub const BORDER_WAVEFORM: u8 = 0x3C;
pub const DATA_ENTRY_MODE: u8 = 0x11;

pub const WRITE_RAM_BW: u8 = 0x24;
pub const DISPLAY_UPDATE_SEQUENCE: u8 = 0x22;
pub const MASTER_ACTIVATION: u8 = 0x20;

//Sleep
pub const DEEP_SLEEP: u8 = 0x10;
pub const DEEP_SLEEP_1: u8 = 0x01;

