//! Writes to the unified log, which Console and the `log` command show.
//!
//! This is what `Logger` does in Swift and `os_log` in C. Both are built on compiler
//! support that Rust lacks, so this calls the function underneath them. It passes every
//! message as one public string, which is all that the logging system needs to know about.

use std::ffi::{CString, c_char, c_void};

/// A place in the unified log, identified by a subsystem and a category.
pub struct Logger {
    log: *mut c_void,
}

// SAFETY: Log objects may be used from any thread, and are never released.
unsafe impl Send for Logger {}
unsafe impl Sync for Logger {}

const OS_LOG_TYPE_ERROR: u8 = 16;

/// The format of every message: one string that isn't redacted.
/// The logging system only accepts formats from this section of the program.
#[unsafe(link_section = "__TEXT,__oslogstring,cstring_literals")]
static FORMAT: [u8; 11] = *b"%{public}s\0";

unsafe extern "C" {
    /// Stands for the program that is logging.
    static __dso_handle: c_void;

    fn os_log_create(subsystem: *const c_char, category: *const c_char) -> *mut c_void;
    fn os_log_type_enabled(log: *mut c_void, kind: u8) -> bool;
    fn _os_log_impl(
        dso: *const c_void,
        log: *mut c_void,
        kind: u8,
        format: *const c_char,
        buffer: *const u8,
        size: u32,
    );
}

impl Logger {
    pub fn new(subsystem: &str, category: &str) -> Self {
        let subsystem = c_string(subsystem);
        let category = c_string(category);
        // SAFETY: Both are valid C strings, which the function copies.
        Self { log: unsafe { os_log_create(subsystem.as_ptr(), category.as_ptr()) } }
    }

    /// Logs a problem that the app can recover from.
    pub fn error(&self, message: &str) {
        // SAFETY: The log object is valid for as long as the program runs.
        if !unsafe { os_log_type_enabled(self.log, OS_LOG_TYPE_ERROR) } {
            return;
        }
        let message = c_string(message);
        // The arguments as the compiler lays them out for `os_log`: a summary (has
        // non-scalar arguments), the number of arguments, then for each one its kind
        // (a public string), its size and its value, here a pointer.
        let mut buffer = [0u8; 12];
        buffer[..4].copy_from_slice(&[0x02, 1, 0x22, 8]);
        buffer[4..].copy_from_slice(&(message.as_ptr() as usize).to_ne_bytes());
        // SAFETY: The buffer describes the arguments that `FORMAT` expects, and the message
        // it points to outlives the call.
        unsafe {
            _os_log_impl(
                &raw const __dso_handle,
                self.log,
                OS_LOG_TYPE_ERROR,
                FORMAT.as_ptr().cast(),
                buffer.as_ptr(),
                buffer.len() as u32,
            );
        }
    }
}

/// Text with a NUL in it is logged up to there.
fn c_string(text: &str) -> CString {
    let end = text.find('\0').unwrap_or(text.len());
    CString::new(&text[..end]).unwrap_or_default()
}
