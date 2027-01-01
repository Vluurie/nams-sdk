use std::backtrace::Backtrace;
use std::env::var;
use std::fmt::{Debug, Write as FmtWrite};
use std::fs::{File, OpenOptions, create_dir_all};
use std::io::{Write, stderr};
use std::panic::set_hook;
use std::process::exit;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use nierbindings::gameext::ui::widget::is_catching_panic;
use nierbindings::paths::logs_dir;
use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::set_global_default;
use tracing::{Event, Level, Metadata, Subscriber, error};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::HSTRING;

use super::InitOptions;
use crate::abi::{is_plugin_loaded, mod_info};

pub(crate) struct Registration {
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    callbacks: fn(&mut InitOptions),
}

static REGISTRATION: OnceLock<Registration> = OnceLock::new();
static OPTIONS: OnceLock<InitOptions> = OnceLock::new();
static LOGGING_READY: AtomicBool = AtomicBool::new(false);

#[doc(hidden)]
pub fn register_plugin(name: &'static str, version: &'static str, callbacks: fn(&mut InitOptions)) {
    let _ = REGISTRATION.set(Registration {
        name,
        version,
        callbacks,
    });
}

pub(crate) fn try_registration() -> Option<&'static Registration> {
    REGISTRATION.get()
}

pub(crate) fn registration() -> &'static Registration {
    try_registration().expect("the plugin was not registered with plugin_config!")
}

pub(crate) fn plugin_name() -> &'static str {
    REGISTRATION.get().map_or("nams", |r| r.name)
}

pub(crate) fn init_plugin_logging() {
    if !LOGGING_READY.swap(true, Ordering::AcqRel) {
        init_logging(registration().name);
    }
}

pub(crate) fn plugin_startup() -> &'static InitOptions {
    OPTIONS.get_or_init(|| {
        set_panic_handler();
        let registration = registration();
        init_plugin_logging();

        let mut options = InitOptions {
            name: registration.name.to_owned(),
            ..Default::default()
        };
        (registration.callbacks)(&mut options);
        if let Some(dll_main) = options.on_dll_main {
            dll_main();
        }
        options
    })
}

struct PluginLogger {
    file: File,
    file_level: Level,
}

struct FieldVisitor {
    message: String,
    fields: String,
}

impl Visit for FieldVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            self.message.push_str(value);
        } else {
            let _ = write!(self.fields, " {}={value}", field.name());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            let _ = write!(self.message, "{value:?}");
        } else {
            let _ = write!(self.fields, " {}={value:?}", field.name());
        }
    }
}

impl Subscriber for PluginLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= self.file_level || *metadata.level() <= Level::INFO
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::from_level(self.file_level.max(Level::INFO)))
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let meta = event.metadata();
        let level = *meta.level();
        let write_file = level <= self.file_level;
        let write_stderr = level <= Level::INFO;
        if !write_file && !write_stderr {
            return;
        }
        let mut visitor = FieldVisitor {
            message: String::new(),
            fields: String::new(),
        };
        event.record(&mut visitor);
        let target = meta.target();
        let body = if visitor.message.is_empty() {
            visitor.fields.trim_start()
        } else {
            visitor.message.as_str()
        };
        let extra = if visitor.message.is_empty() {
            ""
        } else {
            visitor.fields.as_str()
        };
        if write_file {
            let line = format!("{level:>5} {target}: {body}{extra}\n");
            let _ = (&self.file).write_all(line.as_bytes());
        }
        if write_stderr {
            let loc = match (meta.file(), meta.line()) {
                (Some(file), Some(line)) => format!("{file}:{line}: "),
                (Some(file), None) => format!("{file}: "),
                _ => String::new(),
            };
            let line = format!("{level:>5} {target}: {loc}{body}{extra}\n");
            let _ = stderr().write_all(line.as_bytes());
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

fn safe_log_stem(name: &str) -> String {
    if name.is_empty() {
        return "plugin".to_owned();
    }
    name.chars()
        .map(|ch| match ch {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' => ch,
            _ => '_',
        })
        .collect()
}

fn init_logging(name: &str) {
    let logs = logs_dir();
    let stem = safe_log_stem(name);
    let path = logs.join(format!("{stem}.log"));
    let _ = create_dir_all(&logs);
    if !is_plugin_loaded(name)
        && let Err(e) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
    {
        eprintln!("could not open the log file {path:?}: {e}");
        return;
    }
    let file = match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("could not open the log file {path:?}: {e}");
            return;
        }
    };

    let file_level = if cfg!(debug_assertions) {
        Level::DEBUG
    } else {
        Level::INFO
    };
    let subscriber = PluginLogger { file, file_level };
    if let Err(e) = set_global_default(subscriber) {
        eprintln!("could not install the logger: {e}");
    }
}

fn set_panic_handler() {
    set_hook(Box::new(|info| {
        if cfg!(panic = "unwind") && is_catching_panic() {
            error!("caught widget panic: {info}");
            return;
        }
        let (name, version) = try_registration().map_or(("unknown", ""), |r| (r.name, r.version));
        let logs = logs_dir();
        let own_log = logs
            .join(format!("{}.log", safe_log_stem(name)))
            .display()
            .to_string();
        let headline = match mod_info() {
            Some(info) => {
                let who = match info.author() {
                    Some(author) => format!("the author ({author})"),
                    None => "the mod's author".to_owned(),
                };
                let report = match info.issues_url().or(info.support_url()) {
                    Some(url) => format!("Report it to {who} at {url}, not to NAMS."),
                    None => format!("Report it to {who}, not to NAMS."),
                };
                format!(
                    "The mod plugin \"{name}\" {version} of the mod \"{}\" {} hit a bug. {report}",
                    info.mod_id(),
                    info.mod_version().unwrap_or("")
                )
            }
            None => format!(
                "The plugin \"{name}\" {version} hit a bug. Report it to its author, not to NAMS."
            ),
        };
        let message = format!("{headline}\n\n{info}");
        error!("{message}\n{}", Backtrace::force_capture());
        if let Ok(mut nams_log) = OpenOptions::new()
            .append(true)
            .create(true)
            .open(logs.join("nams.log"))
        {
            let _ = writeln!(nams_log, "[Plugin] {headline} {info}");
        }
        if var("CI").is_err() {
            // SAFETY: passes valid UTF-16 `HSTRING` buffers to `MessageBoxW`.
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(format!("{message}\n\nDetails: {own_log}").as_str()),
                    &HSTRING::from(format!("Plugin \"{name}\" crashed").as_str()),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        exit(4);
    }));
}

#[cfg(test)]
mod tests {
    use super::safe_log_stem;

    #[test]
    fn safe_log_stem_sanitizes_path_components() {
        assert_eq!(safe_log_stem(""), "plugin");
        assert_eq!(safe_log_stem("my_plugin-1"), "my_plugin-1");
        assert_eq!(safe_log_stem("../escape\\path"), "___escape_path");
        assert_eq!(safe_log_stem("a/b:c.d"), "a_b_c_d");
    }
}
