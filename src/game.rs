use sandlot::{init, resource, traits::BlendMode as _, ttf};
use std::{ffi::CStr, time::Instant};

use sandlot::{
    color::Rgba, event::Event, pixels::BlendMode, rect::PointF32, renderer::Renderer,
    surface::Surface, window::Window,
};

use sdl3_sys::keycode::{SDLK_F1, SDLK_RETURN};

use crate::{
    atlas::Atlas,
    console::{self, CONSOLE_FONT, PREFIX_TEXT},
    error::Error,
    font::store::{FontId, FontStore},
    util::{self, resource_loader::ResourceLoader},
};

pub struct Game<'ctx, 'vid, 'wnd, 'rnd, 'ttf> {
    // Subsystems:
    pub context: init::Ref<'ctx, init::Context>,
    pub video: init::Ref<'vid, init::Video<'ctx>>,
    pub ttf: init::Ref<'ttf, ttf::Context>,

    // Resources:
    pub window: resource::Ref<'wnd, Window<'ctx, 'vid>>,
    pub renderer: resource::Ref<'rnd, Renderer<'ctx, 'vid, 'wnd>>,

    // Extra:
    pub atlas: Atlas<'ctx, 'vid, 'wnd, 'rnd>,
    pub fonts: FontStore<'ttf>,

    pub console: Option<console::Inner>,
    pub console_cache: console::Cache,

    /// Caches the time at which the frame began, so that all calculations within a frame
    /// are consistent and only a single `rdtsc` (or similar) is performed.
    pub now: Instant,
}

impl<'ctx, 'vid, 'wnd, 'rnd, 'ttf> Game<'ctx, 'vid, 'wnd, 'rnd, 'ttf> {
    pub fn new(
        video: init::Ref<'vid, init::Video<'ctx>>,
        ttf: init::Ref<'ttf, ttf::Context>,
        window: resource::Ref<'wnd, Window<'ctx, 'vid>>,
        renderer: resource::Ref<'rnd, Renderer<'ctx, 'vid, 'wnd>>,
        context: init::Ref<'ctx, init::Context>,
    ) -> Result<Self, sandlot::error::Error> {
        renderer.set_blend_mode(BlendMode::BLEND);

        let res_ldr = ResourceLoader::from_pref()?;
        let mut atlas = Atlas::new();
        let fonts = FontStore::new(ttf, &res_ldr, &mut atlas)?;
        let console_cache = console::Cache::new(&fonts, renderer);

        Ok(Self {
            context,
            video,
            ttf,

            window,
            renderer,

            atlas,
            fonts,

            console: None,
            console_cache,

            now: Instant::now(),
        })
    }

    pub fn main_loop(&mut self) -> Result<(), Error> {
        loop {
            let old = self.renderer.draw_color_f32();
            self.renderer.set_draw_color_f32(Rgba::BLACK);

            self.renderer.clear()?;

            // --- Processing ---
            if !self.process_events() {
                break Ok(());
            }

            // --- Updating ---
            let now = Instant::now();
            let dt = now.duration_since(self.now);
            self.now = now;

            if let Some(ref mut c) = self.console {
                c.update_delta(dt);
            }

            self.atlas.pack(self.context, self.renderer);

            if let Some(ref mut c) = self.console {
                c.draw(
                    &mut self.console_cache,
                    self.renderer,
                    &mut self.fonts,
                    &mut self.atlas,
                );
            }

            self.renderer.present()?;

            self.renderer.set_draw_color_f32(old);
        }
    }

    fn process_events(&mut self) -> bool {
        for evt in self.video.events().iter().collect::<Box<[_]>>() {
            match evt {
                Event::Quit => return false,
                Event::KeyDown(k) => match k.key {
                    SDLK_F1 => _ = self.toggle_console(),
                    SDLK_RETURN => self.process_command(),
                    other => {
                        if let Some(ref mut c) = self.console {
                            c.process_key(
                                &mut self.console_cache,
                                &mut self.fonts,
                                &mut self.atlas,
                                other,
                                self.video,
                            );
                        }
                    }
                },
                Event::MouseWheelMotion(m) => {
                    if let Some(ref mut c) = self.console {
                        c.process_mouse(self.renderer, &mut self.console_cache, m);
                    }
                }
                Event::TextInput(ti) => {
                    let text = unsafe {
                        let cs = CStr::from_ptr(ti.text);
                        str::from_utf8_unchecked(cs.to_bytes())
                    };

                    if let Some(ref mut c) = self.console {
                        c.process_str(
                            &mut self.console_cache,
                            &mut self.fonts,
                            &mut self.atlas,
                            text,
                        );
                    }
                }
                _ => (),
            }
        }

        true
    }

    fn process_command(&mut self) {
        self.console = self.console.take().map(|mut c| {
            c.process_command(self);
            c
        });
    }

    pub fn quit(&self) -> Result<(), sandlot::error::Error> {
        self.video.events().push(&Event::Quit)
    }

    pub fn font_alloc(&mut self, i: FontId, text: &str) {
        self.fonts.alloc(i, text, &mut self.atlas);
    }

    pub fn font_free(&mut self, i: FontId, text: &str) {
        self.fonts.free(i, text);
    }

    pub fn font_draw(&self, id: FontId, text: &str, origin: &mut PointF32, glyph_size: PointF32) {
        self.fonts
            .draw(id, self.renderer, &self.atlas, text, origin, glyph_size);
    }

    pub fn read_atlas_pixels(&self) -> Option<Result<Surface, sandlot::error::Error>> {
        self.atlas
            .texture
            .as_ref()
            .map(|t| util::read_pixels(self.renderer, t.as_ref()))
    }

    pub fn toggle_console(&mut self) -> Result<(), sandlot::error::Error> {
        let wnd = self.window;

        self.console = match self.console.take() {
            None => {
                self.video.enable_text_input(wnd)?;

                let np = self.console_cache.next_placeholder();
                self.font_alloc(CONSOLE_FONT, np);
                self.font_alloc(CONSOLE_FONT, PREFIX_TEXT);

                let data = self.console_cache.writer.data();
                self.fonts.alloc(CONSOLE_FONT, data, &mut self.atlas);
                console::command::help_iter().for_each(|s| self.font_alloc(CONSOLE_FONT, s));

                Some(console::Inner::new(&mut self.console_cache))
            }

            Some(ac) => {
                self.video.disable_text_input(wnd)?;

                self.fonts
                    .free(CONSOLE_FONT, self.console_cache.writer.data());
                self.font_free(CONSOLE_FONT, PREFIX_TEXT);
                self.font_free(CONSOLE_FONT, self.console_cache.current_placeholder());
                self.font_free(CONSOLE_FONT, &ac.field.text);
                console::command::help_iter().for_each(|s| self.font_free(CONSOLE_FONT, s));

                None
            }
        };

        Ok(())
    }

    pub fn writer(&mut self) -> &mut console::Writer {
        &mut self.console_cache.writer
    }
}
