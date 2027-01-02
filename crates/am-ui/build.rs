//! Compiles every font found in `assets/fonts` into the program and records the build commit.

use std::path::{Path, PathBuf};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut fonts: Vec<_> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| ["otf", "ttf", "ttc"].contains(&e.to_ascii_lowercase().as_str()))
        })
        .collect();
    fonts.sort();

    let mut code = String::from("pub static FONTS: &[&[u8]] = &[\n");
    for path in fonts {
        let path = path.canonicalize().expect("font path");
        code.push_str(&format!("    include_bytes!({path:?}),\n"));
    }
    code.push_str("];\n");

    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&out).join("fonts.rs"), code).expect("write fonts.rs");

    emit_build_commit();
}

fn emit_build_commit() {
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .current_dir(&workspace)
        .output()
    {
        if output.status.success() {
            let git_dir = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
            let git_dir = if git_dir.is_absolute() {
                git_dir
            } else {
                workspace.join(git_dir)
            };
            let head = git_dir.join("HEAD");
            if head.exists() {
                println!("cargo:rerun-if-changed={}", head.display());
            }
            if let Ok(head_text) = std::fs::read_to_string(&head) {
                if let Some(reference) = head_text.trim().strip_prefix("ref: ") {
                    let ref_path = git_dir.join(reference);
                    if ref_path.exists() {
                        println!("cargo:rerun-if-changed={}", ref_path.display());
                    }
                }
            }
        }
    }

    let sha = std::env::var("GITHUB_SHA")
        .ok()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.len() >= 7 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .or_else(|| {
            let output = std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&workspace)
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let s = String::from_utf8(output.stdout)
                .ok()?
                .trim()
                .to_ascii_lowercase();
            (s.len() >= 7 && s.bytes().all(|b| b.is_ascii_hexdigit())).then_some(s)
        });

    if let Some(sha) = sha {
        println!("cargo:rustc-env=AM_BUILD_COMMIT={sha}");
    }
}
