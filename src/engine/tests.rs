use super::*;
use crate::entities::{BaseComponent, GameObject, build_game_scene};
use crate::utils::{Transform, Vec2f};
use ascending_graphics::winit::event::{DeviceId, ElementState, MouseButton};
use std::{cell::RefCell, path::Path, rc::Rc, time::Duration};

fn empty_engine() -> InsanityEngine {
    let window =
        serde_json::from_str(r#"{"title":"Test","resolution":{"width":320,"height":240}}"#)
            .unwrap();
    build_insanity_engine(window, InputConfig::default())
}

#[test]
fn startup_loads_nested_sprites_in_order_with_local_transforms() {
    let mut engine = crate::load_engine(Path::new("tests/fixtures/config.json")).unwrap();
    assert!(engine.graphics.is_none());
    assert_eq!(engine.window.title, "Test window");
    let sprites = engine.insanity_api.graphics_manager().drawables();
    assert_eq!(sprites.len(), 2);
    assert_eq!(sprites[0].texture_key(), "parent.png");
    assert_eq!(sprites[1].texture_key(), "child.png");
    let frame = sprites[1].texture_frame();
    assert_eq!(
        (frame.x, frame.y, frame.width, frame.height),
        (4, 6, 16, 24)
    );
    let transform = sprites[1].transform();
    assert_eq!((transform.position.x, transform.position.y), (-3., 5.));
    assert_eq!((transform.scale.x, transform.scale.y), (2., 0.5));
    assert_eq!(transform.rotation, 315.);

    let now = Instant::now();
    advance(&mut engine, now);
    advance(&mut engine, now + Duration::from_millis(50));
    assert_eq!(engine.insanity_api.graphics_manager().drawables().len(), 2);
    engine.set_active_scene(GameScene::new("Empty".into()));
}

#[test]
fn configured_input_is_sampled_once_per_frame_even_without_a_scene() {
    let mut engine = crate::load_engine(Path::new("tests/fixtures/config.json")).unwrap();
    engine
        .insanity_api
        .input_manager()
        .handle_event(&WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state: ElementState::Pressed,
            button: MouseButton::Right,
        });
    let now = Instant::now();
    advance(&mut engine, now);
    assert!(engine.insanity_api.input_manager().is_key_pressed("Use"));
    engine.current_scene = None;
    advance(&mut engine, now + Duration::from_millis(50));
    assert!(engine.insanity_api.input_manager().is_key_held("Use"));
}

#[test]
fn startup_reports_the_path_for_missing_or_invalid_config() {
    for path in ["tests/fixtures/missing.json", "tests/fixtures/nested.json"] {
        let error = crate::load_engine(Path::new(path))
            .err()
            .expect("invalid config");
        assert!(error.contains(path), "{error}");
    }
}

#[test]
fn scene_loader_reports_the_path_for_missing_or_invalid_scenes() {
    let engine = empty_engine();
    for path in ["tests/fixtures/missing.json", "tests/fixtures/config.json"] {
        let error = build_game_scene(Path::new(path), &engine)
            .err()
            .expect("invalid scene");
        assert!(error.contains(path), "{error}");
    }
}

fn advance(engine: &mut InsanityEngine, now: Instant) {
    update_frame(
        &mut engine.clock,
        now,
        &mut engine.insanity_api,
        engine.current_scene.as_ref(),
    );
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hook {
    Create,
    Load,
    Unload,
    Fixed(f32),
    Update(f32),
    Late(f32),
}
use Hook::*;

type Log = Rc<RefCell<Vec<(&'static str, Hook)>>>;

struct Recorder(&'static str, Log);

impl Recorder {
    fn record(&self, hook: Hook) {
        self.1.borrow_mut().push((self.0, hook));
    }
}

impl BaseComponent for Recorder {
    fn on_create(&self, _: &mut InsanityAPI, _: &GameObject) {
        self.record(Create);
    }
    fn on_load(&self, _: &mut InsanityAPI, _: &GameObject) {
        self.record(Load);
    }
    fn on_unload(&self, _: &mut InsanityAPI, _: &GameObject) {
        self.record(Unload);
    }
    fn fixed_update(&self, _: &mut InsanityAPI, _: &GameObject, dt: f32) {
        self.record(Fixed(dt));
    }
    fn on_update(&self, _: &mut InsanityAPI, _: &GameObject, dt: f32) {
        self.record(Update(dt));
    }
    fn on_late_update(&self, _: &mut InsanityAPI, _: &GameObject, dt: f32) {
        self.record(Late(dt));
    }
}

fn object(name: &'static str, log: &Log) -> GameObject {
    let transform = Transform::new(Vec2f::new(0., 0.), 0., Vec2f::new(1., 1.));
    let mut object = GameObject::new(name.into(), transform);
    object.add_game_component(Box::new(Recorder(name, log.clone())));
    object
}

#[test]
fn lifecycle_visits_components_before_children_and_finishes_each_pass_across_roots() {
    let mut engine = empty_engine();
    let log = Log::default();
    let mut parent = object("parent", &log);
    parent.add_game_component(Box::new(Recorder("second", log.clone())));
    parent.add_game_object(object("child", &log));
    parent.on_create(&mut engine.insanity_api);
    assert_eq!(
        log.take(),
        [("parent", Create), ("second", Create), ("child", Create)]
    );

    let mut scene = GameScene::new("Room".into());
    scene.add_game_object(parent);
    scene.add_game_object(object("other", &log));
    engine.set_active_scene(scene);
    let now = Instant::now();
    advance(&mut engine, now);
    advance(&mut engine, now + Duration::from_millis(40));
    engine.set_active_scene(GameScene::new("Empty".into()));

    let expected: Vec<_> = [
        Load,
        Update(0.),
        Late(0.),
        Fixed(FIXED_DELTA_SECONDS),
        Fixed(FIXED_DELTA_SECONDS),
        Update(0.04),
        Late(0.04),
        Unload,
    ]
    .into_iter()
    .flat_map(|hook| ["parent", "second", "child", "other"].map(|name| (name, hook)))
    .collect();
    assert_eq!(log.take(), expected);
}

#[test]
fn scene_switch_unloads_before_loading_and_resets_frame_time() {
    let mut engine = empty_engine();
    let log = Log::default();
    let mut old = GameScene::new("Old".into());
    old.add_game_object(object("old", &log));
    let mut new = GameScene::new("New".into());
    new.add_game_object(object("new", &log));

    let now = Instant::now();
    engine.set_active_scene(old);
    advance(&mut engine, now);
    log.take();
    engine.set_active_scene(new);
    advance(&mut engine, now + Duration::from_secs(3));
    assert_eq!(
        log.take(),
        [
            ("old", Unload),
            ("new", Load),
            ("new", Update(0.)),
            ("new", Late(0.))
        ]
    );
}
