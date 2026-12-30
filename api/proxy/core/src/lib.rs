#[repr(C)]
#[derive(PartialEq, Clone, Copy)]
pub enum RequestedRenderer {
    DX9,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy)]
pub enum RequestedPlatform {
    Win32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Config {
    pub platform: RequestedPlatform,
    pub renderer: RequestedRenderer
}
