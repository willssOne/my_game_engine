use bevy::prelude::*;
use bevy_egui::{ EguiContexts, EguiPlugin, EguiPrimaryContextPass };
use bevy_egui::egui::{ self, LayerId, Ui, UiBuilder };

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default()).add_systems(EguiPrimaryContextPass, ui_runtime);
    }
}

fn ui_runtime(mut contexts: EguiContexts) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut viewport_ui = Ui::new(
        ctx.clone(),
        "viewport".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );

    egui::Panel::right("Outliner")
        .default_size(250.0)
        .resizable(true)
        .show(&mut viewport_ui, |ui| {
            ui.heading("Outliner");

            // THIS is the important line
            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        });

    Ok(())
}