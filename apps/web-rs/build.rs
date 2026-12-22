use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=.generated/build-id");
    println!("cargo:rerun-if-env-changed=GURU_BUILD_ID");
    println!("cargo:rerun-if-env-changed=GURU_WEB_API_ORIGIN");
    let build = fs::read_to_string(".generated/build-id")
        .ok()
        .or_else(|| env::var("GURU_BUILD_ID").ok())
        .unwrap_or_else(|| "development".into());
    println!("cargo:rustc-env=GURU_WEB_BUILD_ID={}", build.trim());
}
