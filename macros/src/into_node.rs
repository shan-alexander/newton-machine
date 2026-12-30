use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Error, Fields, Result, Type};

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_inner(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn expand_inner(input: &DeriveInput) -> Result<TokenStream2> {
    let name = &input.ident;
    let node_ty = parse_into_node_ty(input)?;
    let data = match &input.data {
        Data::Enum(e) => e,
        _ => {
            return Err(Error::new_spanned(
                name,
                "#[derive(IntoNode)] only supports enums (XOR configuration)",
            ));
        }
    };

    if !matches!(node_ty, Type::Path(_)) {
        return Err(Error::new_spanned(
            &node_ty,
            "#[into_node(…)] expects an enum path, e.g. Node or ids::Node",
        ));
    }

    let arms = data.variants.iter().map(|v| {
        let v_ident = &v.ident;
        let pat = match &v.fields {
            Fields::Unit => quote! { Self::#v_ident },
            Fields::Unnamed(_) => quote! { Self::#v_ident (..) },
            Fields::Named(_) => quote! { Self::#v_ident { .. } },
        };
        quote! { #pat => <#node_ty>::#v_ident }
    });

    let (impl_g, ty_g, where_c) = input.generics.split_for_impl();

    Ok(quote! {
        impl #impl_g ::newton_machine::IntoNode for #name #ty_g #where_c {
            type Node = #node_ty;

            fn node(&self) -> Self::Node {
                match self {
                    #(#arms,)*
                }
            }
        }
    })
}

fn parse_into_node_ty(input: &DeriveInput) -> Result<Type> {
    let mut found = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("into_node") {
            continue;
        }
        if found.is_some() {
            return Err(Error::new_spanned(
                attr,
                "duplicate #[into_node(…)]; specify the node enum only once",
            ));
        }
        found = Some(attr.parse_args::<Type>()?);
    }
    found.ok_or_else(|| {
        Error::new_spanned(
            &input.ident,
            "#[derive(IntoNode)] requires #[into_node(NodeEnum)]",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_into_node_attributes_are_errors() {
        for second in ["Node", "ids::Other"] {
            let input = syn::parse_str::<DeriveInput>(&format!(
                "#[into_node(Node)]
                 #[into_node({second})]
                 enum Chart {{ Off }}"
            ))
            .unwrap();
            let err = expand_inner(&input).unwrap_err();
            assert_eq!(
                err.to_string(),
                "duplicate #[into_node(…)]; specify the node enum only once"
            );
        }
    }

    #[test]
    fn single_into_node_attribute_is_accepted() {
        for path in ["Node", "ids::Node"] {
            let input = syn::parse_str::<DeriveInput>(&format!(
                "/// A chart.
                 #[into_node({path})]
                 enum Chart {{ Off }}"
            ))
            .unwrap();
            assert!(expand_inner(&input).is_ok());
        }
    }
}
