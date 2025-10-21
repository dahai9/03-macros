mod enum_from;
mod enum_from_darling;
mod auto_deref;
use enum_from::process_enum_from;
use enum_from_darling::process_enum_from_darling;
use proc_macro::TokenStream;

use crate::auto_deref::procces_auto_deref;

#[proc_macro_derive(EnumFrom)]
pub fn enum_from_derive(input: TokenStream) -> TokenStream {
    process_enum_from(input)
}

#[proc_macro_derive(EnumFromDarling)]
pub fn enum_from_darling_derive(input: TokenStream) -> TokenStream {
    process_enum_from_darling(input)
}

#[proc_macro_derive(AutoDeref,attributes(deref))]
pub fn derive_auto_deref(input: TokenStream) -> TokenStream {
    procces_auto_deref(input)
}