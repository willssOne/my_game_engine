use bevy::prelude::*;
use bevy_egui::{ EguiContexts, EguiPlugin, EguiPrimaryContextPass };
use bevy_egui::egui::{ self, LayerId, Ui, UiBuilder };

use crate::camera::CameraController;
use crate::instance::{ EditorState, InstanceTemplate, create_cube };

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .insert_resource(EditorState {
                instances: vec![InstanceTemplate {
                    name: "DirectionalLight".to_string(),
                    id: rand::random(),
                    mesh: Mesh3d(())
                }],
            })
            .add_systems(EguiPrimaryContextPass, ui_runtime);
    }
}

fn render_instance_template(ui: &mut egui::Ui, instance: &mut InstanceTemplate) {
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

fn ui_runtime(mut contexts: EguiContexts, mut state: ResMut<EditorState>, camera_controller: Query<&CameraController>) -> Result<()> {
    let ctx = contexts.ctx_mut()?;

    let mut viewport_ui = Ui::new(
        ctx.clone(),
        "viewport".into(),
        UiBuilder::new().layer_id(LayerId::background()).max_rect(ctx.viewport_rect())
    );

    let outliner_panel = egui::Panel
        ::right("Outliner")
        .default_size(250.0)
        .resizable(true)
        .show(&mut viewport_ui, |ui| {
            ui.heading("Outliner");

            egui::Panel
                ::top("Explorer")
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

                    egui::ScrollArea
                        ::vertical()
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

        let panel_width = outliner_panel.response.rect.width();
        if let Ok(camera_controller) = camera_controller.single() {
            egui::Area::new("top_right_label".into())
                .fixed_pos(egui::pos2(
                    ctx.viewport_rect().width() - panel_width - 120.0,
                    10.0,
                ))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.label(format!("Camera speed: {}", camera_controller.speed.floor()));
                });
        }

    Ok(())
}
