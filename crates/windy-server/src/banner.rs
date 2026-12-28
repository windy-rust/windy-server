use std::io::{self, IsTerminal, Write};
use windy_server_config::logging::LoggingConfig;
use windy_server_data::packet::CURRENT_MC_VERSION;
use windy_server_world::{CURRENT_BEDROCK_MC_PROTOCOL, CURRENT_BEDROCK_MC_VERSION};

const ART: &str = include_str!("banner.ans");

pub fn try_print(config: &LoggingConfig) -> bool {
    if !config.enabled
        || !config.banner
        || !config.color
        || !tracing::enabled!(tracing::Level::INFO)
        || !io::stdout().is_terminal()
        || std::env::var_os("NO_COLOR").is_some()
    {
        return false;
    }
    let width = std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(80);
    if width < 31 {
        return false;
    }
    let lines = [
        format!(
            "\x1b[38;2;94;211;255mwindy-server\x1b[0m v\x1b[92m{}\x1b[0m",
            env!("CARGO_PKG_VERSION")
        ),
        String::new(),
        format!(
            "\x1b[93mJava    \x1b[92m{}\x1b[0m (Protocol {})",
            CURRENT_MC_VERSION,
            CURRENT_MC_VERSION.protocol_version()
        ),
        format!(
            "\x1b[33mBedrock \x1b[92m{}\x1b[0m (Protocol {})",
            CURRENT_BEDROCK_MC_VERSION, CURRENT_BEDROCK_MC_PROTOCOL
        ),
        String::new(),
        "\x1b[31mwindy-server is currently under heavy development!\x1b[0m".to_owned(),
        String::new(),
        "\x1b[36mIssues   \x1b[0mhttps://github.com/windy-rust/windy-server/issues".to_owned(),
    ];
    let mut out = io::stdout().lock();
    let _ = writeln!(out);
    let art: Vec<_> = ART.lines().collect();
    if width >= 95 {
        let start = art.len().saturating_sub(lines.len()) / 2;
        for row in 0..art.len().max(lines.len()) {
            let image = art.get(row).copied().unwrap_or("");
            let text = row
                .checked_sub(start)
                .and_then(|n| lines.get(n))
                .map_or("", String::as_str);
            let _ = writeln!(out, " {image}    {text}");
        }
    } else {
        for line in art {
            let _ = writeln!(out, " {line}");
        }
        for line in lines {
            let _ = writeln!(out, " {line}");
        }
    }
    let _ = writeln!(out);
    true
}
