//! This crate provides a derive macro for `ConfigType`.

#![recursion_limit = "256"]

mod attrs;
mod config_type;
mod item_enum;
mod item_struct;
mod utils;

use std::str::FromStr;

use proc_macro::TokenStream;
use quote::ToTokens;
use syn::{parse_macro_input, parse_quote};

#[proc_macro_attribute]
pub fn config_type(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::Item);
    let output = config_type::define_config_type(&input);

    #[cfg(feature = "debug-with-rustfmt")]
    {
        utils::debug_with_rustfmt(&output);
    }

    TokenStream::from(output)
}

/// Used to output the `TokenStream` for tests that need to run with nightly features.
///
/// When tests are run for the nightly profile (`CFG_RELEASE_CHANNEL=nightly`) the tests run
/// without any changes. When tests run with the stable channels we set `RUSTC_BOOTSTRAP=true`
/// to enable nightly features on that channel.
///
/// Most nightly-only test should be able to run on the stable channels with
/// `RUSTC_BOOTSTRAP=true`, but in case there are issues that prevent the test from running
/// correctly the stable test can be disabled by explicitly setting
/// `#[nightly_only_test(disallow_stable)]`
///
/// ```rust
/// # use rustfmt_config_proc_macro::nightly_only_test;
///
/// // This test will run on nightly as is and will run on stable with `RUSTC_BOOTSTRAP=1`.
/// #[nightly_only_test]
/// #[test]
/// fn test_needs_nightly_rustfmt() {
///   assert!(true);
/// }
///
/// // This test will only run when on the nightly channel.
/// #[nightly_only_test(disallow_stable)]
/// #[test]
/// fn test_can_only_run_on_nightly_rustfmt() {
///   assert!(true);
/// }
/// ```
#[proc_macro_attribute]
pub fn nightly_only_test(args: TokenStream, input: TokenStream) -> TokenStream {
    // if CFG_RELEASE_CHANNEL is not set we default to nightly, hence why the default is true
    if option_env!("CFG_RELEASE_CHANNEL").map_or(true, |c| c == "nightly" || c == "dev") {
        return input;
    }

    let mut disallow_stable = false;
    if !args.is_empty() {
        // Need to wrap in an `is_empty` check for syn < 2.0.18
        let attr_parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("disallow_stable") {
                disallow_stable = true;
                Ok(())
            } else {
                Err(meta.error("unsupported attribute property"))
            }
        });
        // Parse the args to set `disallow_stable`
        parse_macro_input!(args with attr_parser);
    }
    if disallow_stable {
        TokenStream::from_str("").unwrap()
    } else {
        rustc_bootstrap_test(true, input)
    }
}

/// Used to conditionally output the TokenStream for tests that need to be run on stable only.
///
/// ```rust
/// # use rustfmt_config_proc_macro::stable_only_test;
///
/// // test some `stable` channel behavior
/// #[stable_only_test]
/// #[test]
/// fn test_needs_stable_rustfmt() {
///   assert!(true);
/// }
///
/// // test some `stable` channel behavior with `RUSTC_BOOTSTRAP=1` set to enable nightly features
/// #[stable_only_test(rustc_bootstrap)]
/// #[test]
/// fn test_needs_stable_rustfmt_with_rustc_bootstrap() {
///   assert!(true);
/// }
/// ```
#[proc_macro_attribute]
pub fn stable_only_test(args: TokenStream, input: TokenStream) -> TokenStream {
    if !option_env!("CFG_RELEASE_CHANNEL").map_or(false, |c| c == "stable") {
        // output an empty token stream if CFG_RELEASE_CHANNEL is not set or is not 'stable'
        return TokenStream::from_str("").unwrap();
    }

    let mut bootstrap = false;

    if !args.is_empty() {
        // Need to wrap in an `is_empty` check for syn < 2.0.18
        let attr_parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("rustc_bootstrap") {
                bootstrap = true;
                Ok(())
            } else {
                Err(meta.error("unsupported attribute property"))
            }
        });
        // Parse the args to set `bootstrap`
        parse_macro_input!(args with attr_parser);
    }
    rustc_bootstrap_test(bootstrap, input)
}

/// Wrap tests bodies with temp_env::with_var so that we can decide to set `RUSTC_BOOTSTRAP`.
fn rustc_bootstrap_test(bootstrap: bool, input: TokenStream) -> TokenStream {
    let bootstrap_env = if bootstrap {
        quote::quote!(Some("1"))
    } else {
        quote::quote!(None::<&str>)
    };

    // Parse the test function as an `ItemFn`
    let mut test_fn = parse_macro_input!(input as syn::ItemFn);
    let test_body = &test_fn.block;

    // Wrap the body in `temp_env::with_var` and return it otherwise unchanged.
    test_fn.block = parse_quote!({
         ::temp_env::with_var("RUSTC_BOOTSTRAP", #bootstrap_env, || #test_body)
    });

    let tokens = test_fn.into_token_stream().into();
    tokens
}

/// Used to conditionally output the TokenStream for tests that should be run as part of rustfmts
/// test suite, but should be ignored when running in the rust-lang/rust test suite. Mosty commonly
/// this is because rust-lang/rust mounts the repo in a [read-only filesystem](
/// https://github.com/rust-lang/rust/blob/1.99.0/src/ci/docker/run.sh#L261)
#[proc_macro_attribute]
pub fn rustfmt_only_ci_test(_args: TokenStream, input: TokenStream) -> TokenStream {
    if option_env!("RUSTFMT_CI").is_some() {
        input
    } else {
        let mut token_stream = TokenStream::from_str("#[ignore]").unwrap();
        token_stream.extend(input);
        token_stream
    }
}
