use bevy::prelude::*;

use crate::projectile;
use crate::resolution;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, update_player);
    }
}

#[derive(Component)]
pub struct Player {
    pub shoot_timer: f32,
}

fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    resolution: Res<resolution::Resolution>,
) {
    let player_image = asset_server.load("player.png");
    commands.spawn((
        Sprite::from_image(player_image),
        Transform::from_xyz(
            0.,
            -(resolution.screen_dimensions.y * 0.5) + (resolution.pixel_ratio * 5.),
            0.,
        )
        .with_scale(Vec3::splat(resolution.pixel_ratio)),
        Player { shoot_timer: 0. },
    ));
}

const SPEED: f32 = 200.;
const BULLET_SPEED: f32 = 400.;
const SHOOT_COOLDOWN: f32 = 0.5;

fn update_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut player_query: Query<(&mut Player, &mut Transform)>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    resolution: Res<resolution::Resolution>,
) {
    let (mut player, mut transform) = player_query
        .single_mut()
        .expect("No player could be queried, or multiple player");

    let mut horizontal = 0.;

    if keys.pressed(KeyCode::KeyA) {
        horizontal += -1.;
    }
    if keys.pressed(KeyCode::KeyD) {
        horizontal += 1.;
    }
    transform.translation.x += horizontal * time.delta_secs() * SPEED;

    let left_bound = -resolution.screen_dimensions.x * 0.5;
    let right_bound = resolution.screen_dimensions.x * 0.5;

    if transform.translation.x > right_bound {
        transform.translation.x = right_bound;
    }

    if transform.translation.x < left_bound {
        transform.translation.x = left_bound;
    }
    player.shoot_timer -= time.delta_secs();

    // TODO: CHANGE LOADING ASSET EVERYTIME WITH A RESOURCE
    if keys.pressed(KeyCode::Space) && player.shoot_timer <= 0. {
        player.shoot_timer = SHOOT_COOLDOWN;
        let bullet_texture = asset_server.load("bullet.png");
        commands.spawn((
            Sprite::from_image(bullet_texture),
            Transform::from_translation(transform.translation)
                .with_scale(Vec3::splat(resolution.pixel_ratio)),
            projectile::Projectile {
                speed: BULLET_SPEED,
            },
        ));
    }
}
