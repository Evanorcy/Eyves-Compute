fn main() {
    // The browser build is the real entry point (`panel_web::start`,
    // #[wasm_bindgen(start)]). This binary exists so `cargo run` on the host fails
    // loudly instead of silently rendering nothing.
    eprintln!("panel-web is a wasm target: build with --target wasm32-unknown-unknown");
    std::process::exit(2);
}
