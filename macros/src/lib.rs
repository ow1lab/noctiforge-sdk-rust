use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, parse_macro_input};

#[proc_macro_attribute]
pub fn handler(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        return quote!(compile_error!("#[handler] takes no arguments");).into();
    }
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_none() {
        return syn::Error::new_spanned(&function.sig, "#[handler] requires an async function")
            .to_compile_error()
            .into();
    }
    let name = &function.sig.ident;
    quote! {
        #function

        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        pub extern "C" fn alloc(len: u32) -> u32 {
            ::noctiforge_sdk::runtime::alloc(len)
        }

        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn dealloc(ptr: u32, len: u32) {
            // SAFETY: The host must pass a live allocation and its original length.
            unsafe { ::noctiforge_sdk::runtime::dealloc(ptr, len) }
        }

        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        pub extern "C" fn run(ptr: u32, len: u32) -> u64 {
            // SAFETY: The host must pass a buffer allocated by the SDK's `alloc` export.
            unsafe { ::noctiforge_sdk::runtime::execute(#name, ptr, len) }
        }
    }
    .into()
}
