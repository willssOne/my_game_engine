use bevy::prelude::*;

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui).add_systems(Startup, button_interactions);
    }
}

fn button_interactions()
{
    println!("setting up ui button interacitons")
}

fn setup_ui(mut commands: Commands)
{
    commands.spawn(
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            
            display: Display::Flex,
            flex_direction: FlexDirection::Column,

            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,

            row_gap: Val::Px(20.),

            ..default()
        
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("test bro"),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
            ));
        });
}
