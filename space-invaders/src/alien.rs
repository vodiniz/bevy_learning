use crate::resolution;
use bevy::prelude::*;

pub struct AlienPlugin;

impl Plugin for AlienPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_aliens)
            .add_systems(Update, (update_aliens, manage_alien_logic));
    }
}
#[derive(Component)]
pub struct Alien {
    pub dead: bool,
    pub original_position: Vec3,
}
// A marker component to prevent querying any dead aliens after they have already died
#[derive(Component)]
pub struct Dead;

#[derive(Resource)]
pub struct AlienManager {
    //Direction of Alien movement
    pub direction: f32,

    //we incremente the aliens vertically when this is true once
    pub shift_aliens_down: bool,

    // the distance the closes alien to the edge is from the boundary so that we can correct it to
    // be confinied within the boundary
    pub dist_from_the_boundary: f32,

    //the game will reset when triggered
    pub reset: bool,
}

// widht and height represent the amnount of alians horizontally and vertically which we wish to
// spawn
const WIDTH: i32 = 10;
const HEIGHT: i32 = 5;
const SPACING: f32 = 24.;
const ALIEN_SHIFT_AMOUNT: f32 = 32.;
const SPEED: f32 = 100.;

// spawn our aliens
fn setup_aliens(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    resolution: Res<resolution::Resolution>,
) {
    commands.insert_resource(AlienManager {
        direction: 1.,
        shift_aliens_down: false,
        dist_from_the_boundary: 0.,
        reset: false,
    });
    // load alien texture, root directory by default is assets
    let alien_texture = asset_server.load("alien.png");

    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            let position = Vec3::new(x as f32 * SPACING,y as f32 * SPACING, 0.)
                - (Vec3::X * WIDTH as f32 *SPACING * 0.5) //Center the aliens on the x axis
                - (Vec3::Y * HEIGHT as f32 * SPACING * 1.0) //Displace the aliens below the x axis so that we can displace them to the top of the screen in the next line
                + (Vec3::Y * resolution.screen_dimensions.y * 0.5); //Displace the aliens to the top of the screen
            commands.spawn((
                Sprite::from_image(alien_texture.clone()),
                Transform::from_translation(position)
                    .with_scale(Vec3::splat(resolution.pixel_ratio)),
                Alien {
                    dead: false,
                    original_position: position,
                },
            ));
        }
    }
}

fn update_aliens(
    mut commands: Commands,
    mut alien_query: Query<(Entity, &Alien, &mut Transform, &mut Visibility), Without<Dead>>,
    mut alien_manager: ResMut<AlienManager>,
    resolution: Res<resolution::Resolution>,
    time: Res<Time>,
) {
    for (entity, alien, mut transform, mut visibility) in alien_query.iter_mut() {
        transform.translation.x += time.delta_secs() * alien_manager.direction * SPEED;

        if transform.translation.x.abs() > resolution.screen_dimensions.x * 0.5 {
            alien_manager.shift_aliens_down = true;
            alien_manager.dist_from_the_boundary =
                resolution.screen_dimensions.x * alien_manager.direction * 0.5
                    - transform.translation.x;
        }

        if alien.dead {
            commands.entity(entity).insert(Dead {});
            *visibility = Visibility::Hidden;
        } else {
            *visibility = Visibility::Visible;
        }

        // If the aliens made it out of the screen we have lost the game, and should reset
        if transform.translation.y < -resolution.screen_dimensions.y * 0.5 {
            alien_manager.reset = true;
        }
    }
}

fn manage_alien_logic(
    mut alien_query: Query<(Entity, &Alien, &mut Transform)>,
    mut alien_manager: ResMut<AlienManager>,
    mut commands: Commands,
) {
    if alien_manager.shift_aliens_down {
        alien_manager.shift_aliens_down = false;
        alien_manager.direction *= -1.;

        for (entity, mut alien, mut transform) in alien_query.iter_mut() {
            transform.translation.x += alien_manager.dist_from_the_boundary;
            transform.translation.y -= ALIEN_SHIFT_AMOUNT;
        }
    }

    if alien_manager.reset {
        alien_manager.reset = false;
        alien_manager.direction = 1.;

        for (entity, mut alien, mut transform) in alien_query.iter_mut() {
            transform.translation = alien.original_position;

            //revice the alien from the dead pool
            if !alien.dead {
                commands.entity(entity).remove::<Dead>();
            }
        }
    }
}
