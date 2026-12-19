use super::Drawable;
use crate::utils::{Rect, Transform};
use ascending_graphics::{AtlasSet, GpuRenderer, Image, Vec2, Vec3, Vec4, image};

fn geometry(frame: Rect, transform: &Transform) -> (Vec3, Vec2, Vec4) {
    let uv = Vec4::new(
        frame.x as f32,
        frame.y as f32,
        frame.width as f32,
        frame.height as f32,
    );
    let size = Vec2::new(uv.z * transform.scale.x, uv.w * transform.scale.y);
    // Ascending anchors images at their lower left with Y increasing upward.
    let position = Vec3::new(transform.position.x, -transform.position.y - size.y, 0.);
    (position, size, uv)
}

pub fn upload(
    drawable: &dyn Drawable,
    gpu: &mut GpuRenderer,
    atlas: &mut AtlasSet,
) -> Option<Image> {
    let path = drawable.texture_key();
    let texture = atlas.lookup(&path).or_else(|| {
        let pixels = image::open(&path)
            .map_err(|e| eprintln!("Cannot load {path}: {e}"))
            .ok()?
            .into_rgba8();
        let id = atlas.upload(&path, &pixels, pixels.width(), pixels.height(), 0, gpu);
        if id.is_none() {
            eprintln!("Cannot fit {path} in the texture atlas");
        }
        id
    })?;
    let transform = drawable.transform();
    let (position, size, uv) = geometry(drawable.texture_frame(), &transform);
    let mut image = Image::new(Some(texture), gpu, position, size, uv, 0);
    image.set_rotation_angle(transform.rotation);
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::Vec2f;
    #[test]
    fn scales_geometry_without_scaling_source_frame() {
        let (position, size, uv) = geometry(
            Rect::new(40, 5, 40, 20),
            &Transform::new(Vec2f::new(100., 80.), 0., Vec2f::new(2., 3.)),
        );
        assert_eq!(position, Vec3::new(100., -140., 0.));
        assert_eq!(size, Vec2::new(80., 60.));
        assert_eq!(uv, Vec4::new(40., 5., 40., 20.));
    }
}
