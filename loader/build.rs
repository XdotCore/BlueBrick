use std::env;

fn main() {
    // Taken from dear-imgui-sys
    let include = env::var("DEP_DEAR_IMGUI_IMGUI_INCLUDE_PATH").unwrap();
    let backends = env::var("DEP_DEAR_IMGUI_IMGUI_BACKENDS_PATH").unwrap();

    let dx9_shim = "src/overlay/renderers/imgui_impl_dx9.cpp";
    println!("cargo:rerun-if-changed={dx9_shim}");

    let mut build = cc::Build::new();
    build.cpp(true)
        .std("c++17")
        .include(&include)
        .include(&backends)
        .file(dx9_shim)
        .file(format!("{backends}/imgui_impl_dx9.cpp"));

    // Our side needs to be built with the same defines as theirs
    for (key, value) in env::vars() {
        if let Some(name) = key.strip_prefix("DEP_DEAR_IMGUI_DEFINE_") {
            build.define(name, value.as_str());
        }
    }

    build.compile("bluebrick_imgui");
}
