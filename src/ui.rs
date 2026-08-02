use bevy::prelude::*;
use bevy_egui::{ EguiContexts, EguiPlugin, EguiPrimaryContextPass };
use bevy_egui::egui::{ self, LayerId, Ui, UiBuilder };

use crate::camera::CameraController;
use crate::instance::{ EditorState, InstanceTemplate, EditorContext };

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .insert_resource(EditorState {
                instances: vec![InstanceTemplate {
                    name: "DirectionalLight".to_string(),
                    id: rand::random(),
                    entity: None,
                }],
            })
            .add_systems(EguiPrimaryContextPass, ui_runtime);
    }
}

fn render_instance_template(ui: &mut egui::Ui, instance: &mut InstanceTemplate) -> bool {
    let desired_size = egui::vec2(ui.available_width(), 24.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect));

    row.horizontal(|ui| {
        ui.label(&instance.name);
        ui.label(instance.id.to_string());
    });

    if response.hovered() {
        ui.painter().rect_filled(rect, 4.0, ui.visuals().widgets.hovered.bg_fill);
    }

    response.clicked()
}

fn ui_runtime(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mut editor: EditorContext,
    camera_controller: Query<&CameraController>,
    gizmo_targets: Query<Entity, With<TransformGizmoFocus>>
) -> Result<()> {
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
                        editor.create_cube_instance(Vec3::splat(2.0), Vec3::new(0.0, 5.0, 0.0));
                    }

                    top_ui.separator();

                    egui::ScrollArea
                        ::vertical()
                        .id_salt("explorer_scroll")
                        .auto_shrink([false, false])
                        .show(top_ui, |scroll_ui| {
                            for instance in editor.state.instances.iter_mut() {
                                if render_instance_template(scroll_ui, instance) {
                                    if let Some(entity) = instance.entity {
                                        for target in &gizmo_targets {
                                            commands.entity(target).remove::<TransformGizmoFocus>();
                                        }

                                        commands.entity(entity).insert(TransformGizmoFocus);
                                    }
                                }
                            }
                        });

                    top_ui.allocate_rect(top_ui.available_rect_before_wrap(), egui::Sense::hover());
                });

            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::hover());
        });

    let panel_width = outliner_panel.response.rect.width();
    if let Ok(camera_controller) = camera_controller.single() {
        egui::Area
            ::new("top_right_label".into())
            .fixed_pos(egui::pos2(ctx.viewport_rect().width() - panel_width - 120.0, 10.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.label(format!("Camera speed: {}", camera_controller.speed.floor()));
            });
    }

    Ok(())
}
