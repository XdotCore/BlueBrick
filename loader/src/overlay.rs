mod platforms;
mod renderers;

use std::{error::Error, path::PathBuf, sync::mpsc::{self, Sender}};

use bluebrick_proxy_api::Config;
use bluebrick_mod_api::dear_imgui_rs::{self, Condition, ConfigFlags, FontConfig, FontSource, Key, Ui, WindowFlags};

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

pub struct Overlay {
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

        Self::add_fonts(&mut imgui);

        Ok(Self {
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

    fn add_fonts(imgui: &mut dear_imgui_rs::Context) {
        const FONT_BYTES: &[u8] = include_bytes!("overlay/fonts/CascadiaCode/CascadiaCode.ttf");
        const FONT_ITALIC_BYTES: &[u8] = include_bytes!("overlay/fonts/CascadiaCode/CascadiaCodeItalic.ttf");
        const FONT_EMOJI_BYTES: &[u8] = include_bytes!("overlay/fonts/FluentUIEmoji/FluentUIEmojiFlat.ttf");
        const FONT_SIZE: f32 = 16.0;
        /*let font_range: FontGlyphRanges = FontGlyphRanges::from_slice(&[0x1, 0x1FFFF, 0]);

        // Regular with emojis
        imgui.fonts().add_font(&[
            FontSource::TtfData {
                data: FONT_BYTES,
                size_pixels: FONT_SIZE,
                config: Some(FontConfig {
                    glyph_ranges: font_range.clone(),
                    name: Some(String::from("Cascadia Code")),
                    ..Default::default()
                }),
            },
            FontSource::TtfData {
                data: FONT_EMOJI_BYTES,
                size_pixels: FONT_SIZE,
                config: Some(FontConfig {
                    oversample_h: 1,
                    oversample_v: 1,
                    font_builder_flags: imgui::sys::ImGuiFreeTypeBuilderFlags_LoadColor,
                    glyph_ranges: font_range.clone(),
                    name: Some(String::from("Fluent UI Emoji Flat")),
                    ..Default::default()
                })
            }
        ]);

        // bold
        imgui.fonts().add_font(&[FontSource::TtfData {
            data: FONT_BYTES,
            size_pixels: FONT_SIZE,
            config: Some(FontConfig {
                font_builder_flags: imgui::sys::ImGuiFreeTypeBuilderFlags_Bold,
                glyph_ranges: font_range.clone(),
                name: Some(String::from("Cascadia Code Bold")),
                ..Default::default()
            })
        }]);

        // italic
        imgui.fonts().add_font(&[FontSource::TtfData {
            data: FONT_ITALIC_BYTES,
            size_pixels: FONT_SIZE,
            config: Some(FontConfig {
                glyph_ranges: font_range.clone(),
                name: Some(String::from("Cascadia Code Italic")),
                ..Default::default()
            })
        }]);

        // bold + italic
        imgui.fonts().add_font(&[FontSource::TtfData {
            data: FONT_ITALIC_BYTES,
            size_pixels: FONT_SIZE,
            config: Some(FontConfig {
                font_builder_flags: imgui::sys::ImGuiFreeTypeBuilderFlags_Bold,
                glyph_ranges: font_range.clone(),
                name: Some(String::from("Cascadia Code Bold + Italic")),
                ..Default::default()
            })
        }]);*/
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

        let draw_data = self.imgui.render();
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
