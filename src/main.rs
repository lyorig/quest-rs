#![allow(dead_code)]
#![windows_subsystem = "windows"]

use std::mem::ManuallyDrop;

use sandlot::{
    Result,
    error::Error,
    init::{AppKind, Context, Video},
    msgbox::ButtonLayout,
    rect::Point,
    renderer::Renderer,
    s,
    str::Str,
    ttf,
    window::Window,
};

use crate::game::Game;

mod atlas;
mod console;
mod font;
mod game;
mod util;

fn fail(e: Error) {
    use sandlot::msgbox;
    use sandlot::msgbox::Severity;

    let msg = e.into_cstring();
    chk!(msgbox::show(
        Severity::Error,
        ButtonLayout::LeftToRight,
        s!("Game launch failed"),
        Str::try_from(msg.as_c_str()).unwrap_or(s!("Error is not UTF-8"))
    ));
}

fn run() -> Result<()> {
    let ctx = Context::builder()
        .name(s!("Quest"))
        .version(s!("0.1.0"))
        .creator(s!("lyorig"))
        .kind(AppKind::Game)
        .url(s!("https://github.com/lyorig/quest-rs"))
        .identifier(s!("cz.lyorig.quest"))
        .copyright(s!("Copyright (c) 2026 lyorig. All rights reserved."))
        .build()?;

    let vid = ManuallyDrop::new(Video::init(ctx.as_ref())?);

    let props = ctx.global_properties()?;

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
        ctx.as_ref(),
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
