use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::{ CursorGrabMode, CursorOptions, PrimaryWindow };
use bevy_egui::EguiContexts;

#[derive(Resource)]
pub struct CameraSettings {
    camera_look_button : MouseButton,
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct CameraController {
    pub sensitivity: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            sensitivity: 0.003,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera).add_systems(
            Update,
            (grab_cursor, camera_look, camera_movement).chain()
        );
    }
}

fn grab_cursor(
    mut contexts: EguiContexts,
    mut cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    settings: Res<CameraSettings>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    if ctx.is_pointer_over_egui() {
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
        return Ok(());
    }

    if mouse.pressed(settings.camera_look_button) {
        cursor_options.grab_mode = CursorGrabMode::Locked;
        cursor_options.visible = false;
    } else {
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
    }

    Ok(())
}

fn camera_look(
    mut contexts: EguiContexts,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut camera: Single<(&mut Transform, &mut CameraController), With<MainCamera>>,
    settings: Res<CameraSettings>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    if !mouse.pressed(settings.camera_look_button) || ctx.is_pointer_over_egui() {
        mouse_motion.clear();
        return Ok(());
    }

    let (transform, controller) = &mut *camera;

    let mut delta = Vec2::ZERO;
    for event in mouse_motion.read() {
        delta += event.delta;
    }

    if delta == Vec2::ZERO {
        return Ok(());
    }

    controller.yaw -= delta.x * controller.sensitivity;
    controller.pitch -= delta.y * controller.sensitivity;

    controller.pitch = controller.pitch.clamp(-1.54, 1.54);

    transform.rotation =
        Quat::from_axis_angle(Vec3::Y, controller.yaw) *
        Quat::from_axis_angle(Vec3::X, controller.pitch);

    Ok(())
}

fn camera_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    let speed = 5.0;
    let mut movement = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        movement += *camera.forward();
    }
    if keyboard.pressed(KeyCode::KeyS) {
        movement += *camera.back();
    }
    if keyboard.pressed(KeyCode::KeyA) {
        movement += *camera.left();
    }
    if keyboard.pressed(KeyCode::KeyD) {
        movement += *camera.right();
    }
    if keyboard.pressed(KeyCode::Space) || keyboard.pressed(KeyCode::KeyE) {
        movement += *camera.up();
    }
    if keyboard.pressed(KeyCode::KeyQ) {
        movement -= *camera.up();
    }

    if movement != Vec3::ZERO {
        camera.translation += movement.normalize() * speed * time.delta_secs();
    }
}

fn setup_camera(mut commands: Commands) {
    let yaw = 0.0;
    let pitch = -f32::atan2(5.0, 10.0);

    commands.spawn((
        Camera3d::default(),
        MainCamera,
        CameraController {
            sensitivity: 0.003,
            yaw,
            pitch,
        },
        Transform::from_xyz(0.0, 5.0, 10.0).with_rotation(
            Quat::from_axis_angle(Vec3::Y, yaw) * Quat::from_axis_angle(Vec3::X, pitch)
        ),
    ));

    commands.insert_resource(
        CameraSettings {
            camera_look_button: MouseButton::Right,
        }
    );
}
