#![allow(nonstandard_style)]

use std::{error::Error, sync::{OnceLock, mpsc::{self, Sender}}};

use bluebrick_mod_api::dear_imgui_rs::sys::ImDrawData;
use dlopen::wrapper::{Container, WrapperApi};
use dlopen_derive::WrapperApi;
use detour::static_detour;
use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        Graphics::{Direct3D9::*, Gdi::RGNDATA},
    },
    core::HRESULT,
};

use crate::{BBEvent, BLUEBRICK_HANDLE, overlay::{OverlayEvent, renderers::{RendererEvent, RendererHandle}}};
use crate::overlay::renderers::Renderer;
use crate::overlay::platforms::PlatformHandle;

unsafe extern "C" {
    fn _ImGui_ImplDX9_Init(device: *mut *const IDirect3DDevice9_Vtbl) -> bool;
    fn _ImGui_ImplDX9_NewFrame();
    fn _ImGui_ImplDX9_RenderDrawData(draw_data: *mut ImDrawData);
    fn _ImGui_ImplDX9_CreateDeviceObjects() -> bool;
    fn _ImGui_ImplDX9_InvalidateDeviceObjects();
}

#[derive(WrapperApi)]
struct D3D9Api {
    Direct3DCreate9: unsafe extern "system" fn(sdkversion: u32) -> *mut *const IDirect3D9_Vtbl,
    Direct3DCreate9Ex: unsafe extern "system" fn(sdkversion: u32, id3d9ex: *mut *mut *const IDirect3D9Ex_Vtbl) -> HRESULT,
}

static_detour! {
    static Direct3DCreate9Hook: unsafe extern "system" fn(u32) -> *mut *const IDirect3D9_Vtbl;
    static Direct3DCreate9ExHook: unsafe extern "system" fn(u32, *mut *mut *const IDirect3D9Ex_Vtbl) -> HRESULT;
    static Direct3D9_CreateDeviceHook: unsafe extern "system" fn(*mut *const IDirect3D9_Vtbl, u32, D3DDEVTYPE, HWND, u32, *mut D3DPRESENT_PARAMETERS, *mut *mut *const IDirect3DDevice9_Vtbl) -> HRESULT;
    static Direct3D9_CreateDeviceExHook: unsafe extern "system" fn(*mut *const IDirect3D9Ex_Vtbl, u32, D3DDEVTYPE, HWND, u32, *mut D3DPRESENT_PARAMETERS, *mut D3DDISPLAYMODEEX, *mut *mut *const IDirect3DDevice9Ex_Vtbl) -> HRESULT;
    static Direct3D9_Device_Reset: unsafe extern "system" fn(*mut *const IDirect3DDevice9_Vtbl, *mut D3DPRESENT_PARAMETERS) -> HRESULT;
    static Direct3D9_Device_Present: unsafe extern "system" fn(*mut *const IDirect3DDevice9_Vtbl, *const RECT, *const RECT, HWND, *const RGNDATA) -> HRESULT;
}

pub enum DX9Event {
    SetDevice { ptr: usize, tx: Sender<()> },
}

impl Into<BBEvent> for DX9Event {
    fn into(self) -> BBEvent {
        BBEvent::Overlay(OverlayEvent::Renderer(RendererEvent::DX9(self)))
    }
}

pub struct DX9 {
    device: *mut *const IDirect3DDevice9_Vtbl,
}

impl DX9 {
    fn hook_device(device: *const *const IDirect3DDevice9_Vtbl) {
        static CALL_ONLY_ONCE: OnceLock<()> = OnceLock::new();

        CALL_ONLY_ONCE.get_or_init(|| {
            unsafe {
                // reset imgui when the game does
                let real_reset = (**device).Reset;
                let real_reset = std::mem::transmute(real_reset);

                match Direct3D9_Device_Reset.initialize(real_reset, |this, presentation_parameters| {
                    _ImGui_ImplDX9_InvalidateDeviceObjects();
                    let result = Direct3D9_Device_Reset.call(this, presentation_parameters);
                    _ImGui_ImplDX9_CreateDeviceObjects();

                    return result;
                }) {
                    Err(e) => {
                        let _ = msgbox::create("Could not hook dx9 Reset", &format!("Error: {e:}"), msgbox::IconType::Error);
                    }
                    Ok(_) => {
                        if let Err(e) = Direct3D9_Device_Reset.enable() {
                            let _ = msgbox::create("Could not enable dx9 Reset hook", &format!("Error: {e:}"), msgbox::IconType::Error);
                        }
                    }
                }

                // get present for rendering
                let real_present = (**device).Present;
                let real_present = std::mem::transmute(real_present);

                match Direct3D9_Device_Present.initialize(real_present, |this, source_rect, dest_rect, dest_window_override, dirty_region| {
                    #[allow(irrefutable_let_patterns)]
                    if let Some(bb) = BLUEBRICK_HANDLE.get() && let RendererHandle::DX9(dx9) = &bb.overlay.renderer {
                        static CALL_ONLY_ONCE: OnceLock<()> = OnceLock::new();
                        CALL_ONLY_ONCE.get_or_init(|| {
                            let mut params = Default::default();
                            let _ = ((**this).GetCreationParameters)(this.cast(), &mut params);
                            #[allow(irrefutable_let_patterns)]
                            if let PlatformHandle::Win32(win32) = &bb.overlay.platform {
                                win32.set_window(params.hFocusWindow.0.cast());
                            }

                            dx9.set_device(this);
                        });

                        bb.overlay.draw();

                        let result = Direct3D9_Device_Present.call(this, source_rect, dest_rect, dest_window_override, dirty_region);

                        bb.overlay.post_draw();

                        result
                    } else {
                        Direct3D9_Device_Present.call(this, source_rect, dest_rect, dest_window_override, dirty_region)
                    }
                }) {
                    Err(e) => {
                        let _ = msgbox::create("Could not hook dx9 Present", &format!("Error: {e:}"), msgbox::IconType::Error);
                    }
                    Ok(_) => {
                        if let Err(e) = Direct3D9_Device_Present.enable() {
                            let _ = msgbox::create("Could not enable dx9 Present hook", &format!("Error: {e:}"), msgbox::IconType::Error);
                        }
                    }
                }
            }
        });
    }

    fn hook_directx9(id3d9: *const *const IDirect3D9_Vtbl) {
        // get game device
        unsafe {
            let real_create_device = (**id3d9).CreateDevice;
            let real_create_device = std::mem::transmute(real_create_device);

            match Direct3D9_CreateDeviceHook.initialize(real_create_device, |this, adapter, device_type, focus_window, behavior_flags, presentation_parameters, returned_device_interface| {
                let result = Direct3D9_CreateDeviceHook.call(this, adapter, device_type, focus_window, behavior_flags, presentation_parameters, returned_device_interface);

                Self::hook_device(*returned_device_interface);

                result
            }) {
                Err(e) => {
                    let _ = msgbox::create("Could not hook dx9 CreateDevice", &format!("Error: {e:}"), msgbox::IconType::Error);
                }
                Ok(_) => {
                    if let Err(e) = Direct3D9_CreateDeviceHook.enable() {
                        let _ = msgbox::create("Could not enable dx9 CreateDevice hook", &format!("Error: {e:}"), msgbox::IconType::Error);
                    }
                }
            }
        }
    }

    fn hook_directx9_ex(id3d9ex: *const *const IDirect3D9Ex_Vtbl) {
        // get game device ex
        unsafe {
            let real_create_device_ex = (**id3d9ex).CreateDeviceEx;
            let real_create_device_ex = std::mem::transmute(real_create_device_ex);

            match Direct3D9_CreateDeviceExHook.initialize(
                real_create_device_ex,
                |this, adapter, device_type, focus_window, behavior_flags, presentation_parameters, fullscreen_display_mode, returned_device_interface| {
                    let result = Direct3D9_CreateDeviceExHook.call(this, adapter, device_type, focus_window, behavior_flags, presentation_parameters, fullscreen_display_mode, returned_device_interface);

                    Self::hook_device(*returned_device_interface.cast());

                    result
                },
            ) {
                Err(e) => {
                    let _ = msgbox::create("Could not hook dx9 CreateDeviceEx", &format!("Error: {e:}"), msgbox::IconType::Error);
                }
                Ok(_) => {
                    if let Err(e) = Direct3D9_CreateDeviceExHook.enable() {
                        let _ = msgbox::create("Could not enable dx9 CreateDeviceEx hook", &format!("Error: {e:}"), msgbox::IconType::Error);
                    }
                }
            };
        }
    }

    fn attach_hooks() -> Result<(), Box<dyn Error>> {
        let cont = unsafe { Container::<D3D9Api>::load("d3d9.dll")? };

        unsafe {
            Direct3DCreate9Hook.initialize(cont.Direct3DCreate9, |sdkversion| {
                let id3d9 = Direct3DCreate9Hook.call(sdkversion);
                Self::hook_directx9(id3d9);
                id3d9
            })?;
            Direct3DCreate9Hook.enable()?;

            Direct3DCreate9ExHook.initialize(cont.Direct3DCreate9Ex, |sdkversion, id3d9ex| {
                let result = Direct3DCreate9ExHook.call(sdkversion, id3d9ex);
                Self::hook_directx9(*id3d9ex.cast());
                Self::hook_directx9_ex(*id3d9ex);
                result
            })?;
            Direct3DCreate9ExHook.enable()?;
        }

        Ok(())
    }

    fn init() -> Result<(), Box<dyn Error>> {
        Self::attach_hooks()?;

        Ok(())
    }

    pub fn new() -> Result<Self, Box<dyn Error>> {
        Self::init()?;
        Ok(Self { device: std::ptr::null_mut() })
    }

    fn set_device(&mut self, device: *mut *const IDirect3DDevice9_Vtbl) {
        self.device = device;
        unsafe {
            _ImGui_ImplDX9_Init(device);
        }
    }

    pub fn handle_event(&mut self, event: DX9Event) {
        match event {
            DX9Event::SetDevice { ptr, tx } => {
                _ = tx.send(self.set_device(ptr as _))
            }
        }
    }
}

impl Renderer for DX9 {
    fn new_frame(&self) {
        unsafe {
            _ImGui_ImplDX9_NewFrame();
        }
    }

    fn render(&self, draw_data: *mut ImDrawData) {
        if self.device.is_null() {
            return;
        }
        unsafe {
            // Present runs after the game's EndScene, so open a scene of our own.
            if ((**self.device).BeginScene)(self.device.cast()).is_ok() {
                _ImGui_ImplDX9_RenderDrawData(draw_data);
                let _ = ((**self.device).EndScene)(self.device.cast());
            }
        }
    }
}

pub struct DX9Handle {
    tx: Sender<BBEvent>,
}

impl DX9Handle {
    pub fn new(tx: Sender<BBEvent>) -> Self {
        Self {
            tx
        }
    }
}

impl DX9Handle {
    pub fn set_device(&self, device: *mut *const IDirect3DDevice9_Vtbl) {
        let (sdtx, sdrx) = mpsc::channel();
        _ = self.tx.send(DX9Event::SetDevice { ptr: device as _, tx: sdtx }.into());
        sdrx.recv().expect("Bluebrick thread dropped sdtx");
    }
}
