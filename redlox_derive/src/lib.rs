use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned, ToTokens};
use syn::spanned::Spanned;


fn convert_variant_to_struct(mut variant: syn::Variant) -> TokenStream {
    let ident = variant.ident;
    for f in &mut variant.fields {
        f.vis = syn::Visibility::Public(syn::Token![pub](f.span()))
    }
    let fields = &variant.fields;
    let semicolon = match variant.fields {
        syn::Fields::Named(_) => quote!(),
        syn::Fields::Unnamed(_) => quote!(;),
        syn::Fields::Unit => quote!(;),
    };
    quote! {
        #[repr(packed)]
        #[derive(zerocopy_derive::IntoBytes, zerocopy_derive::TryFromBytes, zerocopy_derive::KnownLayout, zerocopy_derive::Immutable)]
        pub struct #ident #fields #semicolon

        impl __T for #ident {
            const DISCRIMINANT: __D = __D::#ident;
        }
    }
}

fn convert_variant_to_discriminant(variant: syn::Variant) -> TokenStream {
    let ident = variant.ident;
    let discriminant = variant.discriminant.map(|(a, b)| quote!(#a #b));
    quote!(#ident #discriminant)
}

#[proc_macro_attribute]
pub fn packed_enum(_: proc_macro::TokenStream, item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(item as syn::DeriveInput);
    let syn::DeriveInput { ident, data: syn::Data::Enum(syn::DataEnum { variants, .. }), .. } = input else {
        return quote!(compile_error!("Enum expected")).into();
    };
    let trait_ident = format_ident!("{ident}T");
    let discriminant_ident = format_ident!("{ident}D");
    let discriminants = variants.iter().map(|v| convert_variant_to_discriminant(v.clone()));
    let structs = variants.iter().map(|v| convert_variant_to_struct(v.clone()));
    let repr = quote!(u8);
    quote! {
        #[allow(non_snake_case)]
        pub mod #ident {
            use super::{#discriminant_ident as __D, #trait_ident as __T};

            #(#structs)*
        }

        #[derive(zerocopy_derive::IntoBytes, zerocopy_derive::TryFromBytes, zerocopy_derive::KnownLayout, zerocopy_derive::Immutable, PartialEq)]
        #[repr(#repr)]
        pub enum #discriminant_ident {
            #(#discriminants),*
        }

        pub trait #trait_ident: zerocopy::IntoBytes + zerocopy::Immutable {
            const DISCRIMINANT: #discriminant_ident;

            fn write_with_discriminant(&self, mut writer: impl std::io::Write) -> std::io::Result<usize> {
                use zerocopy::IntoBytes as _;
                writer.write_all(Self::DISCRIMINANT.as_bytes())?;
                writer.write_all(self.as_bytes())?;
                Ok(self.as_bytes().len() + 1)
            }
        }
    }.into()
}

struct TryReadItem {
    reader_expr: syn::Expr,
    _colon: syn::Token![:],
    disriminant_t: syn::Type,
    arms: Vec<syn::Arm>
}

impl syn::parse::Parse for TryReadItem {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self {
            reader_expr: input.parse()?,
            _colon: input.parse()?,
            disriminant_t: input.parse()?,
            arms: {
                let mut arms = vec![];
                while !input.is_empty() {
                    arms.push(input.parse()?);
                }
                arms
            }
        })
    }
}

#[proc_macro]
pub fn try_read_packed_enum_from(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // let item: TokenStream = item.into();
    let input = syn::parse_macro_input!(item as TryReadItem);
    let TryReadItem {
        reader_expr,
        disriminant_t,
        arms,
        ..
    } = input;

    let mut reader_ident = format_ident!("__reader_tmp_{}_{}",
        reader_expr.span().start().line,
        reader_expr.span().start().column
    );
    reader_ident.set_span(reader_expr.span().resolved_at(Span::mixed_site()));

    let match_arms = arms.into_iter().map(|a| generate_match_arm(&reader_ident, a));

    quote! {{
        let mut #reader_ident = #reader_expr;
        match crate::util::zerocopy::try_read::<{ ::std::mem::size_of::<#disriminant_t>() }, #disriminant_t>(&mut #reader_ident)?
        {
            #(#match_arms)*
        }
    }}.into()
}

fn generate_match_arm(reader_ident: &syn::Ident, arm: syn::Arm) -> TokenStream {
    let syn::Arm { pat, body, guard, .. } = arm;
    if let Some((iff, expr)) = guard {
        let span = iff.span.join(expr.span()).unwrap();
        return quote_spanned!(span => compile_error!("Guards are not supported")).into();
    }
    if let syn::Pat::Wild(_) = pat {
        return quote!(_ => { #body })
    }
    let struct_path = match &pat {
        syn::Pat::Path(e) => e.into_token_stream(),
        syn::Pat::Struct(e) => syn::ExprPath { attrs: e.attrs.clone(), qself: e.qself.clone(), path: e.path.clone() }.into_token_stream(),
        syn::Pat::TupleStruct(e) => syn::ExprPath { attrs: e.attrs.clone(), qself: e.qself.clone(), path: e.path.clone() }.into_token_stream(),
        syn::Pat::Ident(e) => e.into_token_stream(),
        _ => todo!(),
    };

    quote!(
        #struct_path::DISCRIMINANT => {
            let #pat = crate::util::zerocopy::try_read::<{ ::std::mem::size_of::<#struct_path>() }, #struct_path>(&mut #reader_ident)?;
            #body
        }
    )
}
