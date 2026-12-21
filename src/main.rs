#![allow(dead_code)]
#![warn(clippy::pedantic)]
#![windows_subsystem = "windows"]

use sandlot::{
    init::{AppKind, Context, Video},
    msgbox::ButtonLayout,
    rect::Point,
    renderer::Renderer,
    s, ttf,
    window::Window,
};

use crate::{error::Error, game::Game};

mod atlas;
mod console;
mod error;
mod font;
mod game;
mod util;

fn fail(e: &Error) {
    use sandlot::msgbox;
    use sandlot::msgbox::Severity;

    chk!(msgbox::show(
        Severity::Error,
        ButtonLayout::LeftToRight,
        s!("Game launch failed"),
        e.as_str()
    ));
}

// If you want verbose info, enable `SDL_LOGGING=trace`.
fn run() -> Result<(), Error> {
    let ctx = Context::builder()
        .name(s!("Quest"))
        .version(s!("0.1.0"))
        .creator(s!("lyorig"))
        .kind(AppKind::Game)
        .url(s!("https://github.com/lyorig/quest-rs"))
        .identifier(s!("cz.lyorig.quest"))
        .copyright(s!("Copyright (c) 2026 lyorig. All rights reserved."))
        .build()?;

    let vid = Video::leak(ctx.as_ref())?;

    let props = ctx.global_properties()?;

    let window = Window::builder(props)
        .title(s!("HalodaQuest"))
        .size(Point::new(1280, 720))
        .position(Point::new(Window::POS_CENTERED, Window::POS_CENTERED))
        .resizable(true)
        .build_cleanup(vid)?;

    let renderer = Renderer::builder(props)
        .window(window.as_ref())
        .vsync(1)
        .build_cleanup()?;

    let ttf = ttf::Context::init()?;

    let mut game = Game::new(
        vid,
        ttf.as_ref(),
        window.as_ref(),
        renderer.as_ref(),
        ctx.as_ref(),
    )?;

    game.main_loop()?;

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        fail(&e);
    }
}
