use bevy::prelude::*;
use bevy::log::LogPlugin;
use bevy::diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run() {
    console_error_panic_hook::set_once();
    
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rust Webapp Minigame".to_string(),
                canvas: Some("#bevy-canvas".to_string()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }).set(LogPlugin {
            filter: "info,wgpu_core=warn,wgpu_hal=warn,game=debug".into(),
            level: bevy::log::Level::DEBUG,
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(LogDiagnosticsPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Update, move_sprite)
        .run();
}

#[derive(Component)]
struct MovingSprite;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d::default());
    commands.spawn((
        MovingSprite,
        Sprite::from_color(Color::srgb(0.25, 0.25, 0.75), Vec2::new(50.0, 50.0)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn move_sprite(time: Res<Time>, mut query: Query<&mut Transform, With<MovingSprite>>) {
    for mut transform in &mut query {
        // Position: Use elapsed_secs() for absolute time-based movement (circular path)
        transform.translation.x = time.elapsed_secs().sin() * 200.0;
        transform.translation.y = time.elapsed_secs().cos() * 200.0;

        // Rotation: Use delta_secs() to accumulate rotation frame-by-frame
        // This ensures the rotation speed is constant (e.g., 90 degrees per second) regardless of FPS
        transform.rotate_z(time.delta_secs() * 1.5);
    }
}
