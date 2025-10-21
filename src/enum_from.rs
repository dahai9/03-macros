use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, parse_macro_input};


pub fn process_enum_from(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    // print!("{:#?}", input);
    // get ident
    let ident = input.ident;
    //get enum var
    let data = match input.data {
        Data::Enum(data) => data.variants,
        _ => panic!("EnumFrom can only be used on enums"),
    };
    //get generics
    let generics = input.generics;
    //for each var get ident and fields
    let from_impls = data.iter().map(|variant| {
        let var = &variant.ident;
        match &variant.fields {
            syn::Fields::Unnamed(fields) => {
                if fields.unnamed.len() != 1 {
                    quote! {}
                } else {
                    let field = fields.unnamed.first().expect("");
                    let ty = &field.ty;

                    quote! {
                        impl #generics From<#ty> for #ident #generics {
                            fn from(v :#ty) -> Self{
                                #ident::#var(v)
                            }
                        }
                    }
                }
            }
            _ => quote! {},
        }
    });
    quote! {
        #(#from_impls)*
    }
    .into()
}
