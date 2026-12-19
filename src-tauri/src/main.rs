#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if let Some(first) = args.get(1).map(|s| s.as_str()) {
        if first == "--mcp" || first == "mcp" {
            std::process::exit(loyado_lib::mcp_server::run_stdio_mcp_server());
        }
        if first == "--cli" || first == "cli" {
            std::process::exit(loyado_lib::mcp_server::run_cli(&args[2..]));
        }
    }

    loyado_lib::run();
}
