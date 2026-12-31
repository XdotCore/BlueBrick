mod platforms;
mod renderers;

use std::{error::Error, path::PathBuf, sync::mpsc::{self, Sender}};

use bluebrick_proxy_api::Config;
use bluebrick_mod_api::dear_imgui_rs::{self, Condition, ConfigFlags, FontConfig, FontId, FontLoaderFlags, FontSource, Key, Ui, WindowFlags};
use bluebrick_mod_api::dear_imgui_rs::render::SynchronousRendererConsumer;
use bluebrick_mod_api::dear_imgui_rs::sys;

use crate::{BBEvent, overlay::{platforms::Platform, renderers::Renderer}};
use crate::logger::{MainLogger, main_log};
use crate::overlay::renderers::{RendererEvent, RendererVariant, RendererHandle};
use crate::overlay::platforms::{PlatformEvent, SomePlatform, PlatformHandle};
use crate::subbrick::SubBrickManager;

pub enum OverlayEvent {
    Draw(Sender<()>),
    PostDraw(Sender<()>),
    Platform(PlatformEvent),
    Renderer(RendererEvent),
}

impl Into<BBEvent> for OverlayEvent {
    fn into(self) -> BBEvent {
        BBEvent::Overlay(self)
    }
}

#[allow(unused)]
struct Fonts {
    regular: FontId,
    bold: FontId,
    italic: FontId,
    bold_italic: FontId,
}

pub struct Overlay {
    // Claims the font atlas for a renderer that handles textures. Keep it alive.
    _renderer_consumer: SynchronousRendererConsumer,
    #[allow(unused)]
    fonts: Fonts,
    imgui: dear_imgui_rs::Context,
    platform: SomePlatform,
    renderer: RendererVariant,
    show_hide_key: Key,
    is_showing: bool,
    show_demo_window: bool,
    show_logs: bool,
    show_bricks: bool,
}

impl Overlay {
    pub fn new(config: Config) -> Result<Self, Box<dyn Error>> {
        let platform = SomePlatform::new(config)?;
        let renderer = RendererVariant::new(config)?;

        let mut imgui = dear_imgui_rs::Context::create();

        imgui.set_ini_filename(Some(PathBuf::from("bluebrick/imgui.ini")))?;

        let io = imgui.io_mut();
        let mut flags = io.config_flags();
        flags.insert(ConfigFlags::DOCKING_ENABLE);
        io.set_config_flags(flags);

        let fonts = Self::add_fonts(&mut imgui);
        let renderer_consumer = imgui.create_synchronous_renderer_consumer()?;

        Ok(Self {
            _renderer_consumer: renderer_consumer,
            fonts,
            imgui,
            platform,
            renderer,
            show_hide_key: Key::F3,
            is_showing: true,
            show_demo_window: false,
            show_logs: false,
            show_bricks: false,
        })
    }

    fn add_fonts(imgui: &mut dear_imgui_rs::Context) -> Fonts {
        const FONT_BYTES: &[u8] = include_bytes!("overlay/fonts/CascadiaCode/CascadiaCode.ttf");
        const FONT_ITALIC_BYTES: &[u8] = include_bytes!("overlay/fonts/CascadiaCode/CascadiaCodeItalic.ttf");
        const FONT_SIZE: f32 = 16.0;

        fn config(name: &str, flags: FontLoaderFlags) -> FontConfig {
            FontConfig::new().size_pixels(FONT_SIZE).name(name).font_loader_flags(flags)
        }

        let atlas = imgui.font_atlas();
        let regular_source = || FontSource::ttf_bytes(FONT_BYTES)
            .with_config(config("Cascadia Code", FontLoaderFlags::NONE));

        // Regular with emojis. The first font added is the default font.
        let emoji = std::fs::read(r"C:\Windows\Fonts\seguiemj.ttf").ok();
        let with_emoji = emoji.as_deref().and_then(|data| {
            let emoji_source = FontSource::ttf_bytes(data)
                .with_config(config("Emoji", FontLoaderFlags::LOAD_COLOR));
            atlas.try_add_font(&[regular_source(), emoji_source])
                .map_err(|e| main_log!("Could not load emoji font: {e}"))
                .ok()
        });
        let regular = with_emoji.unwrap_or_else(|| atlas.add_font(&[regular_source()]));

        let add = |data, name, flags| {
            atlas.add_font(&[FontSource::ttf_bytes(data).with_config(config(name, flags))])
        };

        Fonts {
            regular,
            bold: add(FONT_BYTES, "Cascadia Code Bold", FontLoaderFlags::BOLD),
            italic: add(FONT_ITALIC_BYTES, "Cascadia Code Italic", FontLoaderFlags::NONE),
            bold_italic: add(FONT_ITALIC_BYTES, "Cascadia Code Bold + Italic", FontLoaderFlags::BOLD),
        }
    }

    pub fn draw(&mut self, subbrick_manager: &mut SubBrickManager) {
        self.platform.new_frame();
        self.renderer.new_frame();

        let ui = self.imgui.frame();

        if ui.is_key_pressed(self.show_hide_key) {
            self.is_showing = !self.is_showing;
        }

        if ui.is_key_down(Key::T) {
            main_log!("test");
        }

        if self.is_showing {
            
            ui.main_menu_bar(|| {
                ui.menu("Blue Brick", || {
                    ui.menu_item_toggle_no_shortcut("Show Logs", &mut self.show_logs, true);
                    ui.menu_item_toggle_no_shortcut("Show Bricks", &mut self.show_bricks, true);

                    ui.separator();

                    ui.menu_item_toggle_no_shortcut("Show ImGui Demo", &mut self.show_demo_window, true);

                    ui.separator();

                    if ui.menu_item_with_shortcut("Quit", "Alt + F4") {
                        // TODO: ask are you sure
                        std::process::exit(0);
                    }
                });

                ui.menu("Bricks", || {
                    if ui.menu_item("Hello")  {

                    }
                });
            });

            if self.show_logs {
                Self::show_logs(ui, &mut self.show_logs);
            }

            if self.show_bricks {
                Self::show_bricks(ui, &mut self.show_bricks, subbrick_manager);
            }

            if self.show_demo_window {
                ui.show_demo_window(&mut self.show_demo_window);
            }

            subbrick_manager.draw_all(ui);
        }

        // The C++ DX9 backend creates and updates textures itself, so hand it the raw
        // draw data instead of going through Context::render().
        let draw_data = unsafe {
            sys::igRender();
            sys::igGetDrawData()
        };
        self.renderer.render(draw_data);
    }

    fn show_logs(ui: &Ui, opened: &mut bool) {
        ui.window("Log Window").size([900.0, 650.0], Condition::FirstUseEver).flags(WindowFlags::HORIZONTAL_SCROLLBAR).opened(opened).build(|| {
            let mut main_logger = MainLogger::instance();

            main_logger.draw_logs(ui);
        });
    }

    fn show_bricks(ui: &Ui, opened: &mut bool, subbrick_manager: &mut SubBrickManager) {
        ui.window("Loaded Bricks").size([900.0, 650.0], Condition::FirstUseEver).opened(opened).build(|| {
            if let Some(tab_bar) = ui.tab_bar("BrickTabs") {
                if let Some(libraries) = ui.tab_item("Libraries") {
                    subbrick_manager.draw_library_list(ui);
                    
                    libraries.end();
                }

                if let Some(mods) = ui.tab_item("Mods") {
                    subbrick_manager.draw_mod_list(ui);

                    mods.end();
                }

                tab_bar.end();
            }
        });
    }

    pub fn post_draw(&self) {
    }

    pub fn handle_event(&mut self, event: OverlayEvent, subbrick_manager: &mut SubBrickManager) {
        match event {
            OverlayEvent::Draw(tx) => {
                _ = tx.send(self.draw(subbrick_manager));
            }
            OverlayEvent::PostDraw(tx) => {
                _ = tx.send(self.post_draw());
            }
            OverlayEvent::Platform(event) => self.platform.handle_event(event),
            OverlayEvent::Renderer(event) => self.renderer.handle_event(event),
        }
    }
}

pub struct OverlayHandle {
    tx: Sender<BBEvent>,
    platform: PlatformHandle,
    #[allow(unused)]
    renderer: RendererHandle,
}

impl OverlayHandle {
    pub fn new(config: Config, tx: Sender<BBEvent>) -> Self {
        let platform = PlatformHandle::new(config, tx.clone());
        let renderer = RendererHandle::new(config, tx.clone());

        Self {
            tx,
            platform,
            renderer,
        }
    }

    pub fn draw(&self) {
        let (draw_tx, draw_rx) = mpsc::channel();
        self.tx.send(OverlayEvent::Draw(draw_tx).into()).expect("Bluebrick thread died");
        draw_rx.recv().expect("Bluebrick thread dropped draw_tx")
    }

    pub fn post_draw(&self) {
        let (pdtx, pdrx) = mpsc::channel();
        self.tx.send(OverlayEvent::PostDraw(pdtx).into()).expect("Bluebrick thread died");
        pdrx.recv().expect("Bluebrick thread dropped pdrx")
    }
}
