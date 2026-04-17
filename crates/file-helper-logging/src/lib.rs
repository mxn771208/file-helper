use flexi_logger::{DeferredNow, FileSpec, LogSpecBuilder, LoggerHandle};
use log::LevelFilter;
use nu_ansi_term::Color;
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::{io::Write, thread};

static LOGGER_HANDLE: OnceLock<LoggerHandle> = OnceLock::new();

pub type SharedWriter = std::sync::Arc<tokio::sync::Mutex<flexi_logger::writers::FileLogWriter>>;

#[derive(Debug, PartialEq, Eq)]
pub enum Type {
    Init,
    Cmd,
    Excel,
    Image,
    Organize,
    Rename,
    Text,
    System,
}

impl std::fmt::Display for Type {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Init => write!(f, "[Init]"),
            Self::Cmd => write!(f, "[Cmd]"),
            Self::Excel => write!(f, "[Excel]"),
            Self::Image => write!(f, "[Image]"),
            Self::Organize => write!(f, "[Organize]"),
            Self::Rename => write!(f, "[Rename]"),
            Self::Text => write!(f, "[Text]"),
            Self::System => write!(f, "[System]"),
        }
    }
}

#[macro_export]
macro_rules! logging {
    ($level:ident, $type:expr, $($arg:tt)*) => {
        log::$level!(target: "app", "{} {}", $type, format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! logging_error {
    ($type:expr, $expr:expr) => {
        if let Err(err) = $expr {
            log::error!(target: "app", "[{}] {}", $type, err);
        }
    };
    ($type:expr, $fmt:literal $(, $arg:expr)*) => {
        log::error!(target: "app", "[{}] {}", $type, format_args!($fmt $(, $arg)*));
    };
}

fn level_filter_to_string(log_level: log::Level) -> Cow<'static, str> {
    match log_level {
        log::Level::Error => Cow::Owned(Color::Red.paint("ERROR").to_string()),
        log::Level::Warn => Cow::Owned(Color::Yellow.paint("WARN ").to_string()),
        log::Level::Info => Cow::Owned(Color::Green.paint("INFO ").to_string()),
        log::Level::Debug => Cow::Owned(Color::Blue.paint("DEBUG").to_string()),
        log::Level::Trace => Cow::Owned(Color::Purple.paint("TRACE").to_string()),
    }
}

pub fn console_format(
    w: &mut dyn Write,
    now: &mut DeferredNow,
    record: &log::Record,
) -> std::io::Result<()> {
    let current_thread = thread::current();
    let thread_name = current_thread.name().unwrap_or("unnamed");

    let level = level_filter_to_string(record.level());

    let now_str = now.format("%H:%M:%S%.3f").to_string();
    let now_colored = Color::DarkGray.paint(Cow::from(now_str));

    let line = record.line().unwrap_or(0);
    let module = record.module_path().unwrap_or("<unnamed>");
    let module_line = Color::Purple.paint(Cow::from(format!("{}:{}", module, line)));

    let thread_str = Color::Cyan.paint(Cow::from(format!("T{{{}}}", thread_name)));

    write!(
        w,
        "{} {} {} {} {}",
        now_colored,
        level,
        module_line,
        thread_str,
        record.args()
    )
}

pub fn init_log(log_dir: &PathBuf) -> std::io::Result<()> {
    std::fs::create_dir_all(log_dir)?;

    let log_spec = LogSpecBuilder::new().default(LevelFilter::Info).build();

    #[cfg(debug_assertions)]
    let handle = flexi_logger::Logger::with(log_spec)
        .log_to_file(FileSpec::default().directory(log_dir.clone()))
        .format_for_files(flexi_logger::default_format)
        .format_for_stdout(console_format)
        .duplicate_to_stdout(flexi_logger::Duplicate::Info)
        .start()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    #[cfg(not(debug_assertions))]
    let handle = flexi_logger::Logger::with(log_spec)
        .log_to_file(FileSpec::default().directory(log_dir.clone()))
        .format_for_files(flexi_logger::default_format)
        .start()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    LOGGER_HANDLE.set(handle).map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::Other, "Logger already initialized")
    })?;

    Ok(())
}

pub fn is_log_initialized() -> bool {
    LOGGER_HANDLE.get().is_some()
}

pub fn delete_old_logs(log_dir: &PathBuf, days: u32) {
    if days == 0 {
        return;
    }

    if !log_dir.exists() {
        return;
    }

    let now = chrono::Local::now().naive_local();

    if let Ok(entries) = std::fs::read_dir(log_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                if file_name.ends_with(".log") {
                    if let Ok(date_str) = parse_log_date(file_name) {
                        let duration = now.signed_duration_since(date_str);
                        if duration.num_days() > days as i64 {
                            let _ = std::fs::remove_file(&path);
                            log::info!("Deleted old log: {}", file_name);
                        }
                    }
                }
            }
        }
    }
}

fn parse_log_date(file_name: &str) -> Result<chrono::NaiveDateTime, chrono::ParseError> {
    let prefix = file_name.trim_end_matches(".log");
    let parts: Vec<&str> = prefix.split('_').collect();
    if parts.len() >= 3 {
        let date_part = parts[1];
        let time_part = parts[2];
        let dt_str = format!("{} {}", date_part, time_part);
        chrono::NaiveDateTime::parse_from_str(&dt_str, "%Y-%m-%d %H-%M-%S")
    } else {
        chrono::NaiveDateTime::parse_from_str(
            file_name.trim_end_matches(".log"),
            "%Y-%m-%d %H-%M-%S",
        )
    }
}
