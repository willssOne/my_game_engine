use bevy::prelude::*;
use bevy_egui::{ EguiContexts, EguiPlugin, EguiPrimaryContextPass };
use bevy_egui::egui::{ self, LayerId, Ui, UiBuilder };
use rand::Rng;

pub struct InstanceTemplate {
    pub name: String,
    pub id: i32,
}

#[derive(Resource, Default)]
pub struct EditorState {
    pub instances: Vec<InstanceTemplate>,
}

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_plugins(EguiPlugin::default())
        .insert_resource(EditorState {
            instances: vec![
                InstanceTemplate {
                    name: "DirectionalLight".to_string(),
                    id: rand::random()
                },
            ],
        })
        .add_systems(EguiPrimaryContextPass, ui_runtime);
    }
}

fn render_instance_template(ui: &mut egui::Ui, instance: &mut InstanceTemplate)
{
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{}", instance.name));
            ui.label(format!("{}", instance.id));

            if ui.button("-").clicked() {
                println!("selecting {}!", instance.name);
            }
        });
    });
}

fn ui_runtime(
    mut contexts: EguiContexts,
    mut state: ResMut<EditorState>,
) -> Result<()> {
    let ctx = contexts.ctx_mut()?;

    let mut viewport_ui = Ui::new(
        ctx.clone(),
        "viewport".into(),
        UiBuilder::new().layer_id(LayerId::background()).max_rect(ctx.viewport_rect())
    );

    egui::Panel::right("Outliner")
        .default_size(250.0)
        .resizable(true)
        .show(&mut viewport_ui, |ui| {
            ui.heading("Outliner");

            egui::Panel::top("Explorer")
                .default_size(200.0)
                .resizable(true)
                .show(ui, |top_ui| {
                    top_ui.heading("Explorer");
                
                    if top_ui.button("[+] - Add Instance").clicked() {
                        let count = state.instances.len() + 1;
                        state.instances.push(InstanceTemplate {
                            name: format!("Instance_{count}"),
                            id: rand::random(),
                        });
                    }

                    top_ui.separator();

                    egui::ScrollArea::vertical()
                    .id_salt("explorer_scroll")
                    .auto_shrink([false, false])
                    .show(top_ui, |scroll_ui| {
                        for instance in state.instances.iter_mut() {
                            render_instance_template(scroll_ui, instance);
                        }
                    });
                    
                    top_ui.allocate_rect(top_ui.available_rect_before_wrap(), egui::Sense::hover());
                });

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        });

    Ok(())
}