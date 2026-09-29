pub trait LogAndGiveTauriCmdError<T> {
    async fn map_log_and_err(self, tauri_err: &str) -> Result<T, String>;
}

impl<T> LogAndGiveTauriCmdError<T> for Result<T, String> { 
    async fn map_log_and_err(self, tauri_err: &str) -> Result<T, String> {
        match self {
            Err(err_msg) => {
                log::error!("{}", err_msg);
                Err(tauri_err.to_string())
            }
            fine => fine,
        }
    }
}