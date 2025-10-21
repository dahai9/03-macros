use darling::{FromDeriveInput, FromField, ast::Data};
use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(deref))]
struct AutoDeref {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<(), AutoDerefField>,
    #[darling(default)]
    mutable: bool,
    #[darling(default)]
    field: Option<syn::Ident>,
}

#[derive(Debug, FromField)]
struct AutoDerefField {
    ident: Option<syn::Ident>,
    ty: syn::Type,
}

pub fn procces_auto_deref(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let AutoDeref {
        ident,
        generics,
        data: Data::Struct(fields),
        mutable,
        field,
    } = AutoDeref::from_derive_input(&input).unwrap()
    else {
        panic!("AutoDeref only works on structs");
    };

    println!("{:#?}", ident);
    println!("{:#?}", generics);
    println!("{:#?}", fields);
    println!("{:#?}", mutable);
    println!("{:#?}", field);
    let (fd, ty) = if let Some(field) = field {
        match fields.iter().find(|f| f.ident.as_ref().unwrap() == &field) {
            Some(f) => (field, &f.ty),
            None => panic!("field {:?} not found in the data structure", field),
        }
    } else {
        // if only 1 field, use that field
        if fields.len() == 1 {
            let f = fields.iter().next().unwrap();
            (f.ident.as_ref().unwrap().clone(), &f.ty)
        } else {
            panic!("AutoDeref only works on structs with 1 field or with field attribute");
        }
    };
    let mut code = vec![quote! {
        impl #generics std::ops::Deref for #ident #generics {
            type Target = #ty;
            fn deref(&self) -> &Self::Target {
                &self.#fd
            }
        }
    }];
    if mutable {
        code.push(quote! {
            impl #generics std::ops::DerefMut for #ident #generics {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.#fd
                }
            }
        });
    }
    quote! {
        #(#code)*
    }.into()
}
