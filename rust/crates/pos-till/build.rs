// ANCHOR: build
/// The till's own commands, listed so Tauri generates an `allow-…` permission for each. From then on a command is
/// callable only from windows whose capability grants it (capabilities/default.json).
const COMMANDS: &[&str] = &[
    "catalogue",
    "add_to_cart",
    "scan",
    "set_quantity",
    "remove_line",
    "clear_cart",
    "checkout",
    "day_summary",
    "hardware_info",
    "void_invoice",
    "x_reading",
    "z_reading",
    "verify_journal",
    "check_update",
    "install_update",
    "crash_notice",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run the Tauri build script");
}
// ANCHOR_END: build
