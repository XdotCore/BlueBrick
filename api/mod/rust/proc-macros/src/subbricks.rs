use std::ffi::CString;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemStruct, LitCStr, LitStr, Result, Token};
use syn::parse::{Parse, ParseStream};

struct SubBrickNames {
    name: LitStr,
    author: LitStr,
}

impl Parse for SubBrickNames {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = input.parse()?;
        let _ = input.parse::<Token![,]>();
        let author = input.parse()?;
        Ok(SubBrickNames { name, author })
    }
}

pub fn bluebrick_library(args: TokenStream, item: TokenStream) -> TokenStream {
    let SubBrickNames {
        name,
        author,
    } = parse_macro_input!(args as SubBrickNames);

    let name_cstr = LitCStr::new(&CString::new(name.value()).unwrap(), name.span());
    let author_cstr = LitCStr::new(&CString::new(author.value()).unwrap(), author.span());

    let lib = parse_macro_input!(item as ItemStruct);
    let lib_name = &lib.ident;

    quote! {
        const _: () = {
            use std::ffi::{c_char, CStr, CString, c_void};
            use std::sync::LazyLock;

            use bluebrick::dear_imgui_rs;
            use bluebrick::logger::{HasLogger, LibraryLogger, Logger};
            use bluebrick::subbrick::Library;

            #[unsafe(no_mangle)]
            extern "C" fn name() -> *const c_char {
                #name_cstr.as_ptr()
            }

            #[unsafe(no_mangle)]
            extern "C" fn author() -> *const c_char {
                #author_cstr.as_ptr()
            }

            #[unsafe(no_mangle)]
            extern "C" fn version() -> *const c_char {
                static VERSION: LazyLock<CString> = LazyLock::new(|| CString::new(std::env!("CARGO_PKG_VERSION")).unwrap());
                VERSION.as_ptr()
            }

            #[unsafe(no_mangle)]
            extern "C" fn new() -> *mut #lib_name {
                Box::into_raw(Box::new(#lib_name::new()))
            }

            #[unsafe(no_mangle)]
            extern "C" fn init(lib: *mut #lib_name) {
                unsafe {
                    (*lib).init();
                }
            }

            #[unsafe(no_mangle)]
            extern "C" fn enable(lib: *mut #lib_name) -> bool {
                unsafe {
                    (*lib).enable()
                }
            }

            #[unsafe(no_mangle)]
            extern "C" fn disable(lib: *mut #lib_name) -> bool {
                unsafe {
                    (*lib).disable()
                }
            }

            #[unsafe(no_mangle)]
            extern "C" fn set_imgui_ctx(ctx: *mut dear_imgui_rs::sys::ImGuiContext) {
                unsafe {
                    dear_imgui_rs::sys::igSetCurrentContext(ctx);
                }
            }

            #[unsafe(no_mangle)]
            extern "C" fn draw(lib: *mut #lib_name, ui: &dear_imgui_rs::Ui) {
                unsafe {
                    (*lib).draw(ui);
                }
            }

            trait IsLibrary : Library {}
            impl IsLibrary for #lib_name {}

            impl HasLogger for #lib_name {
                fn logger() -> &'static impl Logger {
                    static LOGGER: LazyLock<LibraryLogger> = LazyLock::new(|| LibraryLogger::new(#name));
                    &*LOGGER
                }
            }
        };

        #[repr(C)]
        #lib
    }.into()
}
