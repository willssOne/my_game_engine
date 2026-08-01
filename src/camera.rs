use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::Skybox;
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::{ camera, prelude::* };
use bevy::input::mouse::{ MouseMotion, MouseWheel, MouseScrollUnit };
use bevy::window::{ CursorGrabMode, CursorOptions, PrimaryWindow };
use bevy_egui::EguiContexts;

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct CameraController {
    pub sensitivity: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub camera_look_button: MouseButton,
    pub speed: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            sensitivity: 0.003,
            yaw: 0.0,
            pitch: 0.0,
            camera_look_button: MouseButton::Right,
            speed: 5.0,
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
    camera: Single<&CameraController, With<MainCamera>>
) -> Result {
    let ctx = contexts.ctx_mut()?;

    if ctx.is_pointer_over_egui() {
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
        return Ok(());
    }

    if mouse.pressed(camera.camera_look_button) {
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
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut camera: Single<(&mut Transform, &mut CameraController), With<MainCamera>>
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let (transform, controller) = &mut *camera;

    // Don't look / scroll when button isn't held or pointer is over egui
    if !mouse.pressed(controller.camera_look_button) || ctx.is_pointer_over_egui() {
        mouse_motion.clear();
        mouse_wheel.clear();
        return Ok(());
    }

    let old_controller_speed = controller.speed;

    // ---------- scroll ----------
    for event in mouse_wheel.read() {
        match event.unit {
            MouseScrollUnit::Line => {
                controller.speed += event.y;
            }
            MouseScrollUnit::Pixel => {
                println!("scrolled {} pixels", event.y);
            }
        }
    }

    controller.speed = controller.speed.clamp(0.1, 10.0);
    if controller.speed != old_controller_speed {
        println!("new camera speed: {}", controller.speed);
    }

    // ---------- look ----------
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
    mut camera: Single<(&mut Transform, &CameraController), With<MainCamera>>
) {
    let speed = camera.1.speed;
    let mut movement = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        movement += *camera.0.forward();
    }
    if keyboard.pressed(KeyCode::KeyS) {
        movement += *camera.0.back();
    }
    if keyboard.pressed(KeyCode::KeyA) {
        movement += *camera.0.left();
    }
    if keyboard.pressed(KeyCode::KeyD) {
        movement += *camera.0.right();
    }
    if keyboard.pressed(KeyCode::Space) || keyboard.pressed(KeyCode::KeyE) {
        movement += *camera.0.up();
    }
    if keyboard.pressed(KeyCode::KeyQ) {
        movement -= *camera.0.up();
    }

    if movement != Vec3::ZERO {
        camera.0.translation += movement.normalize() * speed * time.delta_secs();
    }
}

fn setup_camera(mut commands: Commands, asset_server: Res<AssetServer>) {
    let yaw = 0.0;
    let pitch = -f32::atan2(5.0, 10.0);
    let skybox = asset_server.load("cubemaps/skybox.ktx2");

    commands.spawn((
        Camera3d::default(),
        MainCamera,
        CameraController {
            sensitivity: 0.003,
            yaw,
            pitch,
            camera_look_button: MouseButton::Right,
            ..default()
        },
        Transform::from_xyz(0.0, 5.0, 10.0).with_rotation(
            Quat::from_axis_angle(Vec3::Y, yaw) * Quat::from_axis_angle(Vec3::X, pitch)
        ),
        Msaa::Off,
        TemporalAntiAliasing::default(),

        Skybox {
            image: Some(skybox.clone()),
            brightness: 5000.0,
            ..default()
        },

        // HDR environment lighting
        EnvironmentMapLight {
            diffuse_map: skybox.clone(),
            specular_map: skybox,
            intensity: 1.0,
            ..default()
        },

        camera::Hdr,

        Tonemapping::AcesFitted,

        ScreenSpaceAmbientOcclusion::default(),
    ));
}
