#![allow(dead_code)]
#![windows_subsystem = "windows"]

use std::mem::ManuallyDrop;

use sandlot::{
    Result, error::Error, init::Video, msgbox::ButtonLayout, properties::Properties, rect::Point,
    renderer::Renderer, ttf, window::Window,
};

use crate::game::Game;

mod atlas;
mod console;
mod debug;
mod font;
mod game;
mod util;

fn fail(e: Error) {
    use sandlot::msgbox;
    use sandlot::msgbox::Severity;

    dprintln!("Launch error: \"{e}\"");

    let msg = e.into_cstring();
    chk!(msgbox::show(
        Severity::Error,
        ButtonLayout::LeftToRight,
        c"Game launch failed",
        &msg
    ));
}

fn run() -> Result<()> {
    let ctx = sandlot::init::Context::new();
    let vid = ManuallyDrop::new(Video::init(&ctx)?);

    let props = Properties::global()?;

    let window = Window::builder(props)
        .title(c"HalodaQuest")
        .size(Point::new(1280, 720))
        .position(Point::new(Window::POS_CENTERED, Window::POS_CENTERED))
        .resizable(true)
        .build_cleanup(vid.as_ref())?;

    let renderer = Renderer::builder(props)
        .window(window.as_ref())
        .vsync(1)
        .build_cleanup()?;

    let ttf = ttf::Context::init()?;
    let mut game = Game::new(
        vid.as_ref(),
        ttf.as_ref(),
        window.as_ref(),
        renderer.as_ref(),
    )?;

    game.main_loop();

    Ok(())
}

fn main() {
    run().unwrap_or_else(fail);
}
