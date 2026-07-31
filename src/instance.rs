use bevy::prelude::*;

use rand::Rng;

#[derive(Component, Clone, Debug)]
pub struct InstanceTemplate {
    pub name: String,
    pub id: i32,
}

#[derive(Resource, Default)]
pub struct EditorState {
    pub instances: Vec<InstanceTemplate>,
}