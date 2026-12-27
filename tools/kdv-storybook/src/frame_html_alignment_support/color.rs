const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;
const CHANNEL_MASK: u32 = 0xff;

pub(super) fn color_distance(left: u32, right: u32) -> u32 {
    channel_distance(left, right, RED_SHIFT)
        + channel_distance(left, right, GREEN_SHIFT)
        + channel_distance(left, right, 0)
}

fn channel_distance(left: u32, right: u32, shift: u32) -> u32 {
    let left_channel = ((left >> shift) & CHANNEL_MASK) as i32;
    let right_channel = ((right >> shift) & CHANNEL_MASK) as i32;
    left_channel.abs_diff(right_channel)
}
