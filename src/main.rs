mod camera;
mod instance;
mod ui;

use bevy::{ math::VectorSpace, prelude::* };
use bevy::render::view::Msaa;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::picking::{
    mesh_picking::MeshPickingPlugin,
    pointer::PointerButton,
};
use rand::Rng;
use camera::CameraPlugin;
use ui::GameUIPlugin;
use bevy::gizmos::transform_gizmo::{
    TransformGizmoCamera,
    TransformGizmoFocus,
    TransformGizmoPlugin,
};

use crate::instance::{ EditorState, EditorContext };

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(CameraPlugin)
        .add_plugins(MeshPickingPlugin)
        .add_plugins(TransformGizmoPlugin)
        .add_plugins(GameUIPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn on_click_select(
    click: On<Pointer<Click>>,
    mut commands: Commands,
    existing: Query<Entity, With<TransformGizmoFocus>>,
) {
    if click.button != PointerButton::Primary {
        return;
    }

    // Remove the gizmo from anything previously selected
    for entity in &existing {
        commands
            .entity(entity)
            .remove::<TransformGizmoFocus>();
    }

    // Add the gizmo to the clicked entity
    commands
        .entity(click.entity)
        .insert(TransformGizmoFocus);
}

fn setup(mut e: EditorContext) {
    println!("Setup!!");

    // Cube
    e.create_cube_instance(
        Vec3::new(2.0, 2.0, 2.0),
        Vec3::ZERO,
    );
    

    // Plane
    e.commands.spawn((
        Mesh3d(
            e.meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(10.0, 10.0),
            )
        ),
        MeshMaterial3d(e.materials.add(Color::WHITE)),
        Transform::from_xyz(0.0, -1.0, 0.0),
    ));

    // Ambient light
    e.commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.8, 0.85, 1.0),
        brightness: 100.0,
        ..default()
    });

    // Directional light
    e.commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(
            Quat::from_euler(
                EulerRot::XYZ,
                -std::f32::consts::FRAC_PI_4,
                -std::f32::consts::FRAC_PI_4,
                0.0,
            )
        ),
    ));
}