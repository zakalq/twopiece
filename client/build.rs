use std::{env, path::PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let defaults = manifest_dir.join("../assets/audio");
    let custom = manifest_dir.join("../assets/custom/audio");
    println!("cargo:rerun-if-changed={}", defaults.display());
    println!("cargo:rerun-if-changed={}", custom.display());

    for name in ["menu", "battle", "attack", "chest", "hurt", "boss"] {
        let filename = format!("{name}.ogg");
        let exists = custom.join(&filename).is_file() || defaults.join(&filename).is_file();
        println!(
            "cargo:rustc-env=ZAKALQ_AUDIO_{}={}",
            name.to_ascii_uppercase(),
            if exists { "1" } else { "0" }
        );
    }
}
