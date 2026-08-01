mod camera;
mod instance;
mod ui;

use bevy::{math::VectorSpace, prelude::*};
use bevy::render::view::Msaa;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use rand::Rng;
use camera::CameraPlugin;
use ui::GameUIPlugin;

use crate::instance::{create_cube};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(CameraPlugin)
        .add_plugins(GameUIPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>
) {
    println!("Setup!!");

    // cube
    create_cube(&mut commands, &mut meshes, &mut materials, Vec3::new(2.,2.,2.), Vec3::ZERO);

    //plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 10.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_xyz(0.0, -1.0, 0.0),
    ));

    // Directional Light
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            ..default()
        },
    ));
}
