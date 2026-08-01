use bevy::prelude::*;

#[derive(Component, Clone, Debug)]
pub struct InstanceTemplate {
    pub name: String,
    pub id: i32,
    pub entity: Entity,
}

#[derive(Resource, Default)]
pub struct EditorState {
    pub instances: Vec<InstanceTemplate>,
}

pub fn create_cube_instance(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    state: &mut EditorState,

    size: Vec3,
    position: Vec3
) -> Entity {
    let entity = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(materials.add(Color::WHITE)),
            Transform::from_translation(position),
        ))
        .id();

    state.instances.push(InstanceTemplate {
        name: format!("Cube: {}", state.instances.len()),
        id: rand::random(),
        entity,
    });

    entity
}
