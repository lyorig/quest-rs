use sandlot::{
    Result, init,
    rect::{PointF32, PointI32},
    renderer::Renderer,
    resource::Ref,
    ttf::{self, Text, TtfStr},
};

use crate::{
    atlas::Atlas,
    font::{
        Font,
        provider::{GlyphProvider, RefcountGlyphMap},
    },
    util::resource_loader::ResourceLoader,
};

#[derive(Clone, Copy)]
pub struct FontId(u8);

impl FontId {
    pub const UBUNTU_MONO: Self = Self(0);

    fn as_index(self) -> usize {
        usize::from(self.0)
    }
}

/// Contains all fonts used in the game.
pub struct FontStoreGeneric<'t, GP: GlyphProvider> {
    array: [Font<'t, GP>; 1],
}

impl<'t, GP: GlyphProvider> FontStoreGeneric<'t, GP> {
    pub fn new(
        ttf: init::Ref<'t, ttf::Context>,
        rl: &ResourceLoader,
        atlas: &mut Atlas,
    ) -> Result<Self> {
        let ubuntu = Font::new(ttf, &rl.resolve("UbuntuMono.ttf"), 32.0, atlas)?;
        Ok(Self { array: [ubuntu] })
    }

    pub fn alloc(&mut self, id: FontId, text: &str, atlas: &mut Atlas) {
        self.array[id.as_index()].alloc(text, atlas);
    }

    pub fn free(&mut self, id: FontId, text: &str) {
        self.array[id.as_index()].free(text);
    }

    pub fn iter(&self) -> impl Iterator<Item = &Font<'_, GP>> {
        self.array.iter()
    }

    pub fn draw(
        &self,
        id: FontId,
        rnd: Ref<Renderer>,
        atlas: &Atlas,
        text: &str,
        origin: &mut PointF32,
        glyph_size: PointF32,
    ) {
        self.array[id.as_index()].draw(text, rnd, atlas, origin, glyph_size);
    }

    pub fn glyph_size(&self, id: FontId) -> PointI32 {
        let tx = {
            let f = self.array[id.as_index()].font.as_ref();
            let rt = unsafe { TtfStr::new_unchecked("X") };
            Text::new(f, rt).unwrap()
        };

        tx.size()
    }
}

type GlyphMap = RefcountGlyphMap;
pub type FontStore<'a> = FontStoreGeneric<'a, GlyphMap>;
