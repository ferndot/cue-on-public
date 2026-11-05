fn main() {
    // generate_context! fails when frontendDist is missing; the UI build replaces this stub.
    let dist = std::path::Path::new("frontend/build");
    if !dist.exists() {
        std::fs::create_dir_all(dist).expect("create frontend/build");
        std::fs::write(
            dist.join("index.html"),
            "<!doctype html><title>CueOn</title>",
        )
        .expect("write stub index.html");
    }
    tauri_build::build();
}
