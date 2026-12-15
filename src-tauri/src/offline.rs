//! Hält die App offline. Erlaubt ist nur Verkehr innerhalb dieses Geräts.
//!
//! Drei Stellen könnten ins Netz: die Oberfläche (CSP und `guard`), die WebView2-Komponente
//! von Microsoft (`additionalBrowserArgs` in tauri.conf.json) und die Engine (`seal`).

use std::process::Command;
use tauri::{Runtime, Url, plugin::TauriPlugin};

/// Port 9 nimmt nichts an. Programme, die einen Proxy beachten, laufen damit ins Leere.
const DEAD_PROXY: &str = "http://127.0.0.1:9";

fn is_local(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => url
            .host_str()
            .is_some_and(|h| h == "localhost" || h.ends_with(".localhost")),
        "tauri" | "about" => true,
        _ => false,
    }
}

/// Verhindert, dass das Fenster eine fremde Seite öffnet. Die CSP deckt das nicht ab.
pub fn guard<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("offline")
        .on_navigation(|_, url| is_local(url))
        .build()
}

/// Nimmt einer Engine geerbte Einstellungen und Zugangsdaten, mit denen sie ins Netz könnte.
pub fn seal(command: &mut Command) {
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_uppercase();
        if upper.starts_with("LLAMA_") || upper.starts_with("HF_") {
            command.env_remove(&name);
        }
    }
    for name in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
        command.env(name, DEAD_PROXY);
    }
    command.env("NO_PROXY", "127.0.0.1,localhost");
    command.env("HF_HUB_OFFLINE", "1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_pages_are_allowed() {
        for ok in [
            "http://tauri.localhost/",
            "http://localhost:1420/",
            "about:blank",
        ] {
            assert!(is_local(&ok.parse().unwrap()), "{ok}");
        }
        for bad in [
            "https://example.com/",
            "http://localhost.example.com/",
            "http://evil-localhost/",
            "file:///C:/Windows/win.ini",
            "http://192.168.0.1/",
        ] {
            assert!(!is_local(&bad.parse().unwrap()), "{bad}");
        }
    }
}
