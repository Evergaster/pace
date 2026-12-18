use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/sound_backend.c");
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR set by cargo"));
    let obj_path = out_dir.join("sound_backend.o");
    let lib_path = out_dir.join("libsound_backend.a");

    let has_pulse = Command::new("pkg-config")
        .args(["--exists", "libpulse"])
        .status()
        .is_ok_and(|s| s.success());

    let cc = env::var("CC").unwrap_or_else(|_| "clang".to_owned());
    let mut cmd = Command::new(&cc);
    cmd.args(["-O2", "-fPIC", "-c", "src/sound_backend.c", "-o"])
        .arg(&obj_path);
    if has_pulse {
        cmd.arg("-DHAVE_PULSEAUDIO=1");
        if let Ok(output) = Command::new("pkg-config")
            .args(["--cflags", "libpulse"])
            .output()
            && output.status.success()
        {
            for flag in String::from_utf8_lossy(&output.stdout).split_whitespace() {
                cmd.arg(flag);
            }
        }
    }

    let status = cmd.status().expect("failed to invoke C compiler for sound_backend.c");
    assert!(status.success(), "sound_backend.c compilation failed");

    let ar = env::var("AR").unwrap_or_else(|_| "ar".to_owned());
    let ar_status = Command::new(ar)
        .args(["rcs"])
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("failed to archive libsound_backend.a");
    assert!(ar_status.success(), "ar failed for libsound_backend.a");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=sound_backend");
    if has_pulse {
        println!("cargo:rustc-link-lib=pulse");
    }
}
