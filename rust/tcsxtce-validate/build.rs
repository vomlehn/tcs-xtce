//! Says which libxml2 this crate is built against, where its interface
//! differs: before 2.12, a structured error handler is given a plain
//! pointer to the error, and from 2.12 on, a pointer to const.

/// Probes libxml2's version with pkg-config, as the libxml crate finds
/// it, and sets `libxml2_before_2_12` for one older than 2.12.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(libxml2_before_2_12)");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    let lib = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("libxml-2.0")
        .unwrap_or_else(|e| {
            panic!(
                "libxml2's development files weren't found ({e}): install \
                 them, as libxml2-dev (APT) or libxml2-devel (DNF), or \
                 run bin/install-tools"
            )
        });
    let mut parts = lib.version.split('.').map(|p| p.parse::<u32>());
    let major = parts.next().and_then(Result::ok).unwrap_or(0);
    let minor = parts.next().and_then(Result::ok).unwrap_or(0);
    if (major, minor) < (2, 12) {
        println!("cargo::rustc-cfg=libxml2_before_2_12");
    }
}
