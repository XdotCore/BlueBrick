const IMGUI_PATH: &'static str = "../vendor/dear-imgui-rs/dear-imgui-sys/third-party/cimgui/imgui/";

fn add_file(files: &mut Vec<String>, file_path: &str) {
    println!("cargo:rerun-if-changes={file_path}");
    files.push(String::from(file_path));
}

fn add_imgui_files(files: &mut Vec<String>, file_name: &str, bb_folder: &str, imgui_folder: &str) {
    let c = format!("src/overlay/{bb_folder}/{file_name}.cpp");
    let cpp = format!("{IMGUI_PATH}{imgui_folder}/{file_name}.cpp");

    add_file(files, &c);
    add_file(files, &cpp);
}

fn build_imgui_parts() {
    let mut files = Vec::new();

    add_imgui_files(&mut files, "imgui_impl_win32", "platforms", "backends");
    add_imgui_files(&mut files, "imgui_impl_dx9", "renderers", "backends");

    let mut build = cc::Build::new();
    build.files(files)
        .include(IMGUI_PATH)
        .cpp(true)
        .std("c++17");

    for (key, value) in std::env::vars() {
        if let Some(name) = key.strip_prefix("DEP_DEAR_IMGUI_DEFINE_") {
            build.define(name, value.as_str());
        }
    }
    
    build.compile("imgui");
}

fn main() {
    build_imgui_parts();
}
