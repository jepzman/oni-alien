// ANCHOR: build
fn main() {
    // Compiles the .slint markup into Rust at build time; src/main.rs includes it with slint::include_modules!().
    // Debug builds (and so tests) keep element info for the testing API; release builds leave it out.
    let debug = std::env::var("PROFILE").as_deref() == Ok("debug");
    let config = slint_build::CompilerConfiguration::new().with_debug_info(debug);
    slint_build::compile_with_config("ui/till.slint", config)
        .expect("the .slint file should compile");
}
// ANCHOR_END: build
