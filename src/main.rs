mod camera;
mod instance;
mod ui;

use bevy::prelude::*;
use camera::CameraPlugin;
use ui::GameUIPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(CameraPlugin)
        .add_plugins(GameUIPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands : Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>)
{
    println!("Setup!!");

    // cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 2.0, 2.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.2,0.7,1.0))),
        Transform::from_xyz(0., 0., 0.),
    ));

    // Light
    commands.spawn((
        PointLight {
            intensity: 1_500_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(0., 5., 10.)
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