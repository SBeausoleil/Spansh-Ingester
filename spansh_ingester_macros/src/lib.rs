use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, ItemEnum, LitStr, parse_macro_input, parse_quote};

/// Expands `#[rename_serde_postgres("...")]` variant attributes into matching `serde` and `postgres` rename attributes.
///
/// This attribute must be applied to an enum item. Each enum variant can optionally include a
/// `#[rename_serde_postgres("...")]` attribute. The macro removes that helper attribute and injects:
/// - `#[serde(rename = "...")]`
/// - `#[postgres(name = "...")]`
#[proc_macro_attribute]
pub fn expand_renames(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut enum_item: ItemEnum = parse_macro_input!(item as ItemEnum);

    for variant in &mut enum_item.variants {
        let rename_value = extract_rename_serde_postgres_value(&mut variant.attrs);
        if let Some(literal) = rename_value {
            let serde_attr: Attribute = parse_quote!(#[serde(rename = #literal)]);
            let postgres_attr: Attribute = parse_quote!(#[postgres(name = #literal)]);
            variant.attrs.insert(0, postgres_attr);
            variant.attrs.insert(0, serde_attr);
        }
    }

    TokenStream::from(quote! { #enum_item })
}

/// Removes `rename_serde_postgres` attributes from `attrs` and returns its literal argument if present.
///
/// If multiple `rename_serde_postgres` attributes exist on one variant, the last one wins.
fn extract_rename_serde_postgres_value(attrs: &mut Vec<Attribute>) -> Option<LitStr> {
    let mut rename_value: Option<LitStr> = None;

    attrs.retain(|attr| {
        if attr.path().is_ident("rename_serde_postgres") {
            if let Ok(parsed) = attr.parse_args::<LitStr>() {
                rename_value = Some(parsed);
            }
            false
        } else {
            true
        }
    });

    rename_value
}

