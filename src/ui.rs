use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin};

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_systems(Update, ui_runtime)
        .add_systems(Startup, button_interactions)
        .add_plugins(EguiPlugin::default());
    }
}

fn button_interactions()
{
    println!("Setting up ui button interacitons")
}

fn ui_runtime(mut contexts: EguiContexts)
{
    println!("Setting up UI!");
    egui::Window::new("Engine Window").show(contexts.ctx_mut().unwrap(), |ui|
    {

    });
}
