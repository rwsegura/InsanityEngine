use sfml::cpp::FBox;
use sfml::graphics::{Color, RenderTarget, RenderWindow};
use sfml::window::Event;

pub trait GraphicsData {
    fn render(&self, render_target: &mut dyn RenderTarget);
}

pub struct GraphicsController {
    render_window: FBox<RenderWindow>,
    default_clear_color: Color,
}

impl GraphicsController {
    pub fn new(render_window: FBox<RenderWindow>) -> GraphicsController {
        GraphicsController {
            render_window,
            default_clear_color: Color {
                r: 100,
                g: 149,
                b: 255,
                a: 0,
            },
        }
    }

    pub fn refresh_graphics_scene(&mut self) {
        self.render_window.clear(self.default_clear_color);
    }

    pub fn render_graphics(&mut self, graphics_data: &Vec<Box<dyn GraphicsData>>) {
        for data in graphics_data {
            data.render(&mut *self.render_window);
        }

        self.update_window();
    }

    pub fn is_active(&self) -> bool {
        self.render_window.is_open()
    }

    fn update_window(&mut self) {
        while let Some(event) = self.render_window.poll_event() {
            match event {
                Event::Closed => self.render_window.close(),
                _ => {}
            }
        }

        self.render_window.display();
    }
}
