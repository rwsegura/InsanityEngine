use crate::graphics::controller::GraphicsData;
use crate::graphics::Drawable;
use sfml::graphics::{IntRect, RenderTarget, Sprite, Texture, Transformable};
use sfml::system::Vector2f;
use std::borrow::Borrow;

struct StaticTransform {
    position: Vector2f,
    rotation: Vector2f,
    scale: Vector2f,
    texture_rect: IntRect,
}

pub struct StaticGraphicsData {
    texture_key: String,
    transforms: Vec<StaticTransform>,
}

impl StaticGraphicsData {
    pub fn new(texture_key: String) -> StaticGraphicsData {
        StaticGraphicsData {
            texture_key,
            transforms: vec![],
        }
    }

    pub fn add_new_drawable(&mut self, drawable: &dyn Drawable) {
        let transform = drawable.transform();
        let texture_frame = drawable.texture_frame();

        let position = Vector2f::new(transform.position.x, transform.position.y);
        let rotation = Vector2f::new(transform.rotation.x, transform.rotation.y);
        let scale = Vector2f::new(transform.scale.x, transform.scale.y);

        let texture_rect = IntRect::new(
            texture_frame.x as i32,
            texture_frame.y as i32,
            texture_frame.width as i32,
            texture_frame.height as i32,
        );

        let static_transform = StaticTransform {
            position,
            rotation,
            scale,
            texture_rect,
        };
        self.transforms.push(static_transform)
    }
}

impl GraphicsData for StaticGraphicsData {
    fn render(&self, render_target: &mut dyn RenderTarget) {
        let texture_result = Texture::from_file(&*self.texture_key);

        let mut texture = Texture::new().unwrap();
        if texture_result.is_ok() {
            texture = texture_result.unwrap();
        }

        for transform in &self.transforms {
            let mut sprite = Sprite::with_texture(&*texture);
            sprite.set_texture_rect(transform.texture_rect);
            sprite.set_position(transform.position);
            sprite.set_scale(transform.scale);

            render_target.draw(&sprite)
        }
    }
}

pub fn build_static_graphics_data(
    texture_key: String,
    drawable_list: &Vec<Box<dyn Drawable>>,
) -> Box<dyn GraphicsData> {
    let mut static_graphics_data = StaticGraphicsData::new(texture_key);

    for drawable in drawable_list {
        static_graphics_data.add_new_drawable(drawable.borrow());
    }

    return Box::new(static_graphics_data);
}
