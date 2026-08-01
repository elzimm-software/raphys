use std::cell::Cell;
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::process::exit;
use std::sync::Mutex;
use glutin_window::{GlutinWindow, OpenGL};
use opengl_graphics::GlGraphics;
use piston::{EventSettings, Events, RenderArgs, RenderEvent, Size, UpdateArgs, UpdateEvent, WindowSettings};
use crate::engine::Engine;
use crate::view::View;

mod engine;
mod physics_object;
mod view;

pub struct Raphys {
    open_gl_ver: OpenGL,
    init: bool,
    window: MaybeUninit<GlutinWindow>,
    gl: MaybeUninit<GlGraphics>,
    engine: Engine,
}

impl Raphys {
    fn new() -> Self {
        Self {
            open_gl_ver: OpenGL::V3_2,
            init: false,
            window: MaybeUninit::uninit(),
            gl: MaybeUninit::uninit(),
            engine: Engine::new(),
        }
    }

    fn render(&mut self, args: &RenderArgs)  {
        self.engine.render();
    }

    fn update(&mut self, args: &UpdateArgs) {

    }

    pub fn init_window<T: Into<String>, S: Into<Size>>(&mut self, title: T, size: S) {
        self.window = MaybeUninit::new(WindowSettings::new(title, size)
            .graphics_api(self.open_gl_ver)
            .exit_on_esc(true)
            .build()
            .expect("Failed to create window"));
        self.gl = MaybeUninit::new(GlGraphics::new(self.open_gl_ver));
        self.init = true;
    }

    pub fn run<R: FnMut(&mut Self, &RenderArgs), U: FnMut(&mut Self, &UpdateArgs)>(&mut self, mut render: R, mut update: U) -> ! {
        if self.init {
            panic!("Must initialize window before running main loop.");
        }
        let mut events = Events::new(EventSettings::new());
        while let Some(e) = events.next(unsafe {self.window.assume_init_mut()}) {
            if let Some(args) = e.render_args() {
                self.render(&args);
                render(self, &args)
            }

            if let Some(args) = e.update_args() {
                self.update(&args);
                update(self, &args)
            }
        }
        exit(0);
    }
}

impl Deref for Raphys {
    type Target = Engine;

    fn deref(&self) -> &Self::Target {
        &self.engine
    }
}

impl DerefMut for Raphys {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.engine
    }
}