use crate::font::store::FontId;

pub mod command;

macro_rules! mod_reexport {
    ($name:ident) => {
        mod $name;
        pub use $name::*;
    };
}

mod_reexport!(cache);
mod_reexport!(writer);
mod_reexport!(inner);

pub mod field;

pub const PREFIX_TEXT: &str = "raine1@Arctic~ %";
pub const CONSOLE_FONT: FontId = FontId::UBUNTU_MONO;
