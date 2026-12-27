use std::ffi::OsStr;
use std::process::Command;

pub(crate) struct ProcessService;

impl ProcessService {
    pub(crate) fn create_command(program: impl AsRef<OsStr>) -> Command {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;

            /* WHY: GUI から呼び出した補助コマンドでコンソールを前面に出さない。 */
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let mut command = Command::new(program);
            command.creation_flags(CREATE_NO_WINDOW);
            command
        }
        #[cfg(not(windows))]
        Command::new(program)
    }
}
