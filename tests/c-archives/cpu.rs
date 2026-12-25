//! Tell if this processor has an x86-64 level: `cpu v3` or `cpu v4`.
//! Build with `rustc -O tests/c-archives/cpu.rs -o cpu`. Exit 0 when the level
//! is present, 1 when it is not, 2 for a bad argument.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let present = match level.as_str() {
        "v3" | "x86-64-v3" => has_v3(),
        "v4" | "x86-64-v4" => has_v4(),
        _ => {
            eprintln!("usage: cpu v3|v4");
            std::process::exit(2);
        }
    };
    println!("{level} {}", if present { "yes" } else { "no" });
    std::process::exit(if present { 0 } else { 1 });
}
