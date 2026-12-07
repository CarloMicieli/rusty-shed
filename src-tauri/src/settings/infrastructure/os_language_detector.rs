use crate::core::domain::Language;
use crate::settings::application::ports::OSLanguageDetector;
use crate::settings::domain::language_detection::parse_language_code;

/// Implementation of OSLanguageDetector using tauri-plugin-os
pub struct TauriOSLanguageDetector;

impl OSLanguageDetector for TauriOSLanguageDetector {
    fn detect_language(&self) -> Language {
        match tauri_plugin_os::locale() {
            Some(locale) => parse_language_code(&locale),
            None => Language::English, // Fallback to English if detection fails
        }
    }
}
