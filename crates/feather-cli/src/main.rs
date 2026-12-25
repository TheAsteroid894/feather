use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use feather_electron::{CompatLevel, CompatibilityTracker};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "--version" | "-V" => {
            println!("feather {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "info" => {
            println!("Feather Runtime v{}", env!("CARGO_PKG_VERSION"));
            println!("Target OS: {}", env::consts::OS);
            println!("Target Arch: {}", env::consts::ARCH);
            println!("Primary Renderer: Phase 1 Native Surface (Phase 2: Servo)");
            println!("Chromium / WebView2: None (forbidden)");
            ExitCode::SUCCESS
        }
        "check" => {
            let target = args.get(1).map(String::as_str).unwrap_or(".");
            run_compat_check(Path::new(target))
        }
        other => {
            eprintln!("Unknown command: '{other}'\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn run_compat_check(project_dir: &Path) -> ExitCode {
    let pkg_path = project_dir.join("package.json");
    if !pkg_path.exists() {
        eprintln!("No package.json found at {}", pkg_path.display());
        return ExitCode::FAILURE;
    }

    let content = match fs::read_to_string(&pkg_path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to read {}: {err}", pkg_path.display());
            return ExitCode::FAILURE;
        }
    };

    let json: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("Invalid JSON in {}: {err}", pkg_path.display());
            return ExitCode::FAILURE;
        }
    };

    let name = json
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("(unnamed)");
    let has_electron = has_dep(&json, "electron");

    println!("Feather Compatibility Report for '{name}'");
    println!("  Electron dependency detected: {has_electron}");

    let tracker = CompatibilityTracker::new();
    for api in ["app", "BrowserWindow", "ipcMain", "ipcRenderer", "dialog", "Menu"] {
        let level = tracker.check_api(api);
        println!("  API {api:<16} -> {level:?}");
    }

    let _ = CompatLevel::Supported;
    ExitCode::SUCCESS
}

fn has_dep(json: &serde_json::Value, pkg: &str) -> bool {
    ["dependencies", "devDependencies"].iter().any(|section| {
        json.get(section)
            .and_then(|s| s.as_object())
            .map(|map| map.contains_key(pkg))
            .unwrap_or(false)
    })
}

fn print_help() {
    println!(
        "feather {} — Lightweight, Chromium-free desktop runtime CLI\n\n\
         USAGE:\n\
           feather <COMMAND>\n\n\
         COMMANDS:\n\
           info             Display Feather runtime and platform information\n\
           check [dir]      Inspect a project's package.json for Electron compatibility\n\
           -h, --help       Print help\n\
           -V, --version    Print version",
        env!("CARGO_PKG_VERSION")
    );
}
