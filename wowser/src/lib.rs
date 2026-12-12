#![allow(
    dead_code,
    mismatched_lifetime_syntaxes,
    unreachable_code,
    unused_assignments,
    unused_imports,
    unused_mut,
    unused_parens,
    clippy::byte_char_slices,
    clippy::chunks_exact_to_as_chunks,
    clippy::get_first,
    clippy::manual_is_multiple_of,
    clippy::manual_repeat_n,
    clippy::non_canonical_partial_ord_impl,
    clippy::ptr_eq,
    clippy::question_mark,
    clippy::suspicious_open_options,
    clippy::to_string_trait_impl,
    clippy::unnecessary_fallible_conversions,
    clippy::useless_borrows_in_formatting,
    clippy::useless_nonzero_new_unchecked
)]

extern crate wowser_glfw;

/// See util::logging::log for more details
macro_rules! log {
    ($($args:tt)+) => (
        $crate::log!($($args)+)
    );
}

#[macro_export]
macro_rules! assert_in {
    ($needle:expr, $($haystack:expr),+) => {
        let haystack = Vec::from($($haystack),+);
        assert!(haystack.contains(&$needle));
    };
}

pub mod browser;
pub mod css;
pub mod font;
pub mod garbage_collector;
pub mod html;
pub mod image;
pub mod js;
pub mod math_parse;
pub mod net;
pub mod parse;
pub mod render;
pub mod startup;
pub mod ui;
pub mod util;
