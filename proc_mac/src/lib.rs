use core::str::FromStr;
use proc_macro2::TokenStream;
use proc_macro2_diagnostics::{Diagnostic, SpanDiagnosticExt};
use syn::spanned::Spanned;

/// Ignoring any input. Generate a plain `fn main`.
#[proc_macro]
pub fn generate_main_ok(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    proc_macro::TokenStream::from_str("fn main() {}").unwrap()
}

/// Ignoring any input. Fail with panic.
#[proc_macro]
pub fn generate_main_panic(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    panic!("MESSAGE FROM generate_main_panic")
}

fn my_generate_main_mp2d(input: TokenStream) -> Result<TokenStream, Diagnostic> {
    Err(input.span().error("MESSAGE FROM my_generate_main_mp2d"))
}

#[proc_macro]
pub fn generate_main_mp2d(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match my_generate_main_mp2d(tokens.into()) {
        Ok(tokens) => tokens.into(),
        Err(diag) => diag.emit_as_expr_tokens().into(),
    }
}
