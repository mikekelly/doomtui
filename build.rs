use std::path::Path;

fn main() {
    let doomgeneric_dir = Path::new("tmp/terminal-doom/src/doomgeneric");

    let c_files: Vec<_> = std::fs::read_dir(doomgeneric_dir)
        .expect("failed to read doomgeneric directory")
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("c") {
                Some(path)
            } else {
                None
            }
        })
        .collect();

    cc::Build::new()
        .files(&c_files)
        .include(doomgeneric_dir)
        .define("_THREADSAFE", None)
        .flag("-fno-sanitize=undefined")
        .warnings(false)
        .extra_warnings(false)
        .compile("doomgeneric");
}
