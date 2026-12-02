use proc_macro::*;
use quote::quote;

/// DEAR FUTURE SELF: This was a bad idea. I realize that now
#[proc_macro_derive(StateSetManager)]
pub fn derive_state_set_manager(input: TokenStream) -> TokenStream {
    let input: syn::DeriveInput = syn::parse_macro_input!(input as syn::DeriveInput);
    if let syn::Data::Struct(data) = input.data {
        if let Some(t) = &data.fields.iter().find_map(move |field: &syn::Field| {
            if let Some(ident) = &field.ident {
                if ident.to_string() == "state" {
                    return Some(&field.ty);
                }
            }
            None
        }) {
            let name: syn::Ident = input.ident;
            return TokenStream::from(quote!(
                impl StateSetManager<#t> for #name {
                    fn configure(&self, schedule: &mut bevy_ecs::prelude::Schedule, state: #t) -> &Self {
                        schedule.configure_sets(state.run_if(move |manager: bevy_ecs::prelude::Res<Self>| manager.state == state));
                        self
                    }

                    fn switch(&mut self, state: #t) {
                        self.state = state;
                    }
                }
            ));
        }
        return TokenStream::from(
            syn::Error::new(input.ident.span(), "Missing 'state' attr").to_compile_error(),
        );
    }
    TokenStream::from(syn::Error::new(input.ident.span(), "Not a struct").to_compile_error())
}

/// Declare something as only existing on either the client or server. In a build that does not include the declared "side", it is stripped out.
#[proc_macro_attribute]
#[allow(unreachable_code, unused)]
pub fn sided(attr: TokenStream, item: TokenStream) -> TokenStream {
    #[cfg(not(feature = "multiplayer"))]
    return item;
    match attr.to_string().as_str() {
        #[cfg(feature = "client")]
        "Client" => item,
        #[cfg(feature = "server")]
        "Server" => item,
        tag => {
            if !["Client", "Server"].contains(&tag) {
                TokenStream::from(
                    syn::Error::new(Span::call_site().into(), "Invalid side").to_compile_error(),
                )
            } else {
                TokenStream::new()
            }
        }
    }
}
