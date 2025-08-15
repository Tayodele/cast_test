use std::{mem::size_of, time::Instant};

#[repr(C)]
#[derive(Debug, Default, Clone)]
struct Frame {
    marker: u8,
    header: u32,
    body: [u8; 18],
    footer: u16,
    checksum: u16,
}

impl Frame {
    fn from_slice(slice: &[u8]) -> Self {
        Self {
            marker: slice[0],
            header: u32::from_le_bytes([slice[1], slice[2], slice[3], slice[4]]),
            body: [slice[5], slice[6], slice[7], slice[8], slice[9], slice[10], slice[11], slice[12], slice[13], slice[14], slice[15], slice[16], slice[17], slice[18], slice[19], slice[20], slice[21], slice[22]],
            footer: u16::from_le_bytes([slice[23], slice[24]]),
            checksum: u16::from_le_bytes([slice[25], slice[26]]),
        }
    }
}

#[derive(Debug, Default, Clone)]
#[allow(dead_code)]
struct RustFrame {
    marker: u8,
    header: u32,
    body: [u8; 18],
    footer: u16,
    checksum: u16,
}

impl RustFrame {
    fn from_slice(slice: &[u8]) -> Self {
        Self {
            marker: slice[0],
            header: u32::from_le_bytes([slice[1], slice[2], slice[3], slice[4]]),
            body: [slice[5], slice[6], slice[7], slice[8], slice[9], slice[10], slice[11], slice[12], slice[13], slice[14], slice[15], slice[16], slice[17], slice[18], slice[19], slice[20], slice[21], slice[22]],
            footer: u16::from_le_bytes([slice[23], slice[24]]),
            checksum: u16::from_le_bytes([slice[25], slice[26]]),
        }
    }
}

fn cast_frame(frame: &[u8]) -> *const Frame {
    frame.as_ptr() as *const Frame
}

fn test_safe_unpacked_deserialize(frames: &mut [RustFrame], data: &[u8]) {
    for i in 0..1024 {
        let idx = i * size_of::<RustFrame>();
        let frame = RustFrame::from_slice(&data[idx..idx + size_of::<Frame>()]);
        frames[i] = frame;
    }
}


fn test_safe_packed_deserialize(frames: &mut [Frame], data: &[u8]) {
    for i in 0..1024 {
        let idx = i * size_of::<Frame>();
        let frame = Frame::from_slice(&data[idx..idx + size_of::<Frame>()]);
        frames[i] = frame;
    }
}

fn test_unsafe_deserialize(frames: &mut [*const Frame], data: &[u8]) {
    for i in 0..1024 {
        let idx = i * size_of::<Frame>();
        let frame = cast_frame(&data[idx..idx + size_of::<Frame>()]);
        frames[i] = frame;
    }
}

fn main() {
    let data: [u8; size_of::<Frame>() * 1024] = [0x12; size_of::<Frame>() * 1024];
    let mut frames = vec![Frame::default(); 1024];
    let now = Instant::now();
    test_safe_packed_deserialize(&mut frames, &data);
    let duration = now.elapsed();
    println!("Time taken (packed): {:?}", duration);
    let mut frames = vec![RustFrame::default(); 1024];
    let now = Instant::now();
    test_safe_unpacked_deserialize(&mut frames, &data);
    let duration = now.elapsed();
    println!("Time taken (unpacked): {:?}", duration);
    let mut frames = vec![std::ptr::null(); 1024];
    let now = Instant::now();
    test_unsafe_deserialize(&mut frames, &data);
    let duration = now.elapsed();
    println!("Time taken (ptr): {:?}", duration);
    println!("{:?}", unsafe {frames[0].as_ref().unwrap()});
}