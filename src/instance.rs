use bevy::{ecs::system::SystemParam, prelude::*};
use bevy::picking::prelude::*;

use crate::on_click_select;

#[derive(Component, Clone, Debug)]
pub struct InstanceTemplate {
    pub name: String,
    pub id: i32,
    pub entity: Option<Entity>,
}

#[derive(Resource, Default)]
pub struct EditorState {
    pub instances: Vec<InstanceTemplate>,
}

#[derive(SystemParam)]
pub struct EditorContext<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
    pub state: ResMut<'w, EditorState>,
}

impl<'w, 's> EditorContext<'w, 's> {
    pub fn create_cube_instance(
        &mut self,
        size: Vec3,
        position: Vec3,
    ) -> Entity {
        // Create the Bevy entity
        let entity = self.commands
            .spawn((
                Mesh3d(
                    self.meshes.add(
                        Cuboid::new(size.x, size.y, size.z)
                    )
                ),
                MeshMaterial3d(
                    self.materials.add(Color::WHITE)
                ),
                Transform::from_translation(position),
                TransformGizmoFocus,
            ))
            .observe(on_click_select)
            .id();

        // Create the editor's record of that entity
        let count = self.state.instances.len();

        self.state.instances.push(InstanceTemplate {
            name: format!("Cube: {count}"),
            id: rand::random(),
            entity: Some(entity),
        });

        // Return the Entity ID
        entity
    }
}