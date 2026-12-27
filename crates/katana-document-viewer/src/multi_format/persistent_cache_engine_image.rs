use super::CacheKey;
use std::io;

#[cfg(test)]
#[path = "persistent_cache_engine_image_tests.rs"]
mod tests;

const MACH_HEADER_WORDS: usize = 8;
const LOAD_COMMAND_HEADER_BYTES: usize = 8;
const UUID_COMMAND_KIND: u32 = 0x1b;
const UUID_COMMAND_MIN_BYTES: usize = 24;
const UUID_BYTES: usize = 16;
const UUID_OFFSET: usize = 8;
const UUID_END: usize = UUID_OFFSET + UUID_BYTES;
const LOAD_COMMAND_COUNT_INDEX: usize = 5;
const COMMAND_KIND_OFFSET: usize = 0;
const COMMAND_SIZE_OFFSET: usize = 4;
const COMMAND_WORD_BYTES: usize = 4;

unsafe extern "C" {
    fn _dyld_get_image_header(image_index: u32) -> *const u8;
}

pub(super) fn digest() -> io::Result<String> {
    /* WHY: dyldが保持する起動imageのUUIDは、pathの置換とASLRの影響を受けない。 */
    let header = unsafe { _dyld_get_image_header(0) };
    Ok(CacheKey::digest(&image_uuid(header)?))
}

fn invalid_image() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "running Mach-O image has no valid UUID",
    )
}

fn image_uuid(header: *const u8) -> io::Result<[u8; UUID_BYTES]> {
    /* WHY: macOSの対応archは64bitで、dyldのheaderとload commandsはprocessの間有効。 */
    let header =
        unsafe { header.cast::<[u32; MACH_HEADER_WORDS]>().as_ref() }.ok_or_else(invalid_image)?;
    let commands = unsafe {
        std::slice::from_raw_parts(
            (header as *const [u32; MACH_HEADER_WORDS])
                .add(1)
                .cast::<u8>(),
            header[LOAD_COMMAND_COUNT_INDEX] as usize,
        )
    };
    uuid_from_commands(commands)
}

fn uuid_from_commands(mut commands: &[u8]) -> io::Result<[u8; UUID_BYTES]> {
    while commands.len() >= LOAD_COMMAND_HEADER_BYTES {
        let kind = command_word(commands, COMMAND_KIND_OFFSET);
        let size = command_word(commands, COMMAND_SIZE_OFFSET) as usize;
        if size < LOAD_COMMAND_HEADER_BYTES || size > commands.len() {
            return Err(invalid_image());
        }
        if kind == UUID_COMMAND_KIND {
            if size < UUID_COMMAND_MIN_BYTES {
                return Err(invalid_image());
            }
            let mut uuid = [0; UUID_BYTES];
            uuid.copy_from_slice(&commands[UUID_OFFSET..UUID_END]);
            if uuid == [0; UUID_BYTES] {
                return Err(invalid_image());
            }
            return Ok(uuid);
        }
        commands = &commands[size..];
    }
    Err(invalid_image())
}

fn command_word(commands: &[u8], offset: usize) -> u32 {
    let mut bytes = [0; COMMAND_WORD_BYTES];
    bytes.copy_from_slice(&commands[offset..offset + COMMAND_WORD_BYTES]);
    u32::from_le_bytes(bytes)
}
