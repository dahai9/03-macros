use darling::{
    FromDeriveInput, FromField, FromVariant,
    ast::{Data, Fields, Style},
};
use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[derive(FromDeriveInput)]
struct EnumFromDarling {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<EnumVariants, ()>,
}
#[derive(FromVariant, Debug)]
struct EnumVariants {
    ident: syn::Ident,
    fields: Fields<EnumFields>,
}
#[derive(FromField, Debug)]
struct EnumFields {
    ty: syn::Type,
}

pub fn process_enum_from_darling(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    // parse to
    let EnumFromDarling {
        ident,
        generics,
        data: Data::Enum(data),
    } = EnumFromDarling::from_derive_input(&input).expect("cant parse EnumFromDarling")
    else {
        panic!("EnumFromDarling can only be used on enums");
    };

    // println!("{:#?}", ident);
    // println!("{:#?}", generics);
    // println!("{:#?}", data);

    let from_into = data.iter().map(|variant| {
        let var = &variant.ident;
        match &variant.fields.style {
            Style::Tuple if variant.fields.len() == 1 => {
                let field = &variant
                    .fields
                    .fields
                    .iter()
                    .next()
                    .expect("should have a field");
                let ty = &field.ty;
                quote! {
                    impl #generics From<#ty> for #ident #generics {
                        fn from(v :#ty) -> Self{
                            #ident::#var(v)
                        }
                    }
                }
            }
            _ => quote! {},
        }
    });

    quote! {
        #(#from_into)*
    }
    .into()
}
