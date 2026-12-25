/// Checks if we're in a nightly build.
///
/// The environment variable `CFG_RELEASE_CHANNEL` is set during the rustc bootstrap
/// to "stable", "beta", or "nightly" depending on what toolchain is being built.
/// If we are being built as part of the stable or beta toolchains, we want
/// to disable unstable configuration options[^exception].
///
/// If we're being built by cargo (e.g., `cargo +nightly install rustfmt-nightly`),
/// `CFG_RELEASE_CHANNEL` is not set. As we only support being built against the
/// nightly compiler when installed from crates.io, default to nightly mode.
///
/// [^exception]: A user may choose to set the unstable `RUSTC_BOOTSTRAP` environment variable
/// to enable nightly features when running on "stable" or "beta" rustfmt. rustfmt's stability
/// guarantee does not apply to nightly features so a user who opts in to nightly features outside
/// of the nightly release channel does so at their own risk.
#[macro_export]
macro_rules! is_nightly_channel {
    () => {
        option_env!("CFG_RELEASE_CHANNEL").map_or(true, |c| c == "nightly" || c == "dev")
            || std::env::var("RUSTC_BOOTSTRAP").ok().is_some()
    };
}
