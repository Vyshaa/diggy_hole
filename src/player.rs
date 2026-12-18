use bevy::prelude::*;

use crate::{
    background::Tile,
    grid_geometry::{GridGeometry, InBounds},
};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Velocity(pub f32);

#[derive(Component)]
pub struct Direction(Vec2);

#[derive(Component)]
pub struct Hitbox(pub Aabb2d);

#[derive(Component)]
pub struct Projectile;

#[derive(Bundle)]
struct ProjectileBundle {
    projectile: Projectile,
    velocity: Velocity,
    sprite: Sprite,
    direction: Direction,
    transform: Transform,
    hitbox: Hitbox,
}

impl ProjectileBundle {
    fn new(pos: Vec2, dir: Vec2) -> Self {
        Self {
            projectile: Projectile,
            velocity: Velocity(80.),
            sprite: Sprite {
                color: Color::srgb(1., 1., 1.),
                custom_size: Some(Vec2::new(8., 8.)),
                ..Default::default()
            },
            direction: Direction(dir),
            transform: Transform::from_translation(pos.extend(0.)),
            hitbox: Hitbox(Aabb2d::new(pos, Vec2::new(4., 4.))),
        }
    }
}

pub fn move_projectile(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Hitbox, &mut Direction, &Velocity), With<Projectile>>,
    tile_query: Query<&Hitbox, (With<Tile>, Without<Projectile>)>,
) {
    for (mut transform, mut hitbox, mut direction, velocity) in query.iter_mut() {
        let dt = velocity.0 * time.delta_secs();

        let movement = direction.0.normalize_or_zero() * dt;

        let mut next_hitbox = hitbox.0;
        next_hitbox.translate_by(movement);

        for tile_hitbox in tile_query.iter() {
            if next_hitbox.intersects(&tile_hitbox.0) {
                let delta = hitbox.0.center() - tile_hitbox.0.center();

                let overlap_x =
                    hitbox.0.half_size().x + tile_hitbox.0.half_size().x - delta.x.abs();

                let overlap_y =
                    hitbox.0.half_size().y + tile_hitbox.0.half_size().y - delta.y.abs();

                if overlap_x < overlap_y {
                    direction.0.x *= -1.;
                } else {
                    direction.0.y *= -1.;
                }
                break;
            }
        }

        let movement = direction.0.normalize_or_zero() * dt;

        transform.translation += movement.extend(0.);
        hitbox.0.translate_by(movement);
    }
}

#[derive(Bundle)]
pub struct PlayerBundle {
    player: Player,
    velocity: Velocity,
    sprite: Sprite,
    transform: Transform,
    hitbox: Hitbox,
}

impl PlayerBundle {
    pub fn new(asset_server: &AssetServer) -> Self {
        let cat = asset_server.load("cat.png");
        Self {
            player: Player,
            velocity: Velocity(200.),
            sprite: Sprite {
                image: cat.clone(),
                custom_size: Some(Vec2::new(64., 64.)),
                image_mode: SpriteImageMode::Scale(SpriteScalingMode::FitCenter),
                ..Default::default()
            },
            transform: Transform::from_xyz(0., 0., 0.),
            hitbox: Hitbox(Aabb2d::new(Vec2::ZERO, Vec2::new(32.0, 32.0))),
        }
    }
}

#[derive(Component)]
struct MainCamera;

pub fn setup_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, MainCamera));
    commands.spawn(PlayerBundle::new(&asset_server));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Up,
    Down,
    Left,
    Right,
    Attack,
}

fn pressed(input: &ButtonInput<KeyCode>, action: Action) -> bool {
    match action {
        Action::Up => input.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]),
        Action::Down => input.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]),
        Action::Left => input.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]),
        Action::Right => input.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]),
        Action::Attack => input.any_pressed([KeyCode::Space]),
    }
}

pub fn move_player(
    time: Res<Time>,
    query: Single<(&mut Sprite, &mut Transform, &mut Hitbox, &Velocity), With<Player>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    geometry: Res<GridGeometry>,
    mut commands: Commands,
) {
    let (mut sprite, mut transform, mut hitbox, velocity) = query.into_inner();
    let dt = velocity.0 * time.delta_secs();
    let mut direction = Vec2::ZERO;

    if pressed(&keyboard_input, Action::Right) {
        direction.x = 1.;
        sprite.flip_x = true;
    } else if pressed(&keyboard_input, Action::Left) {
        direction.x = -1.;
        sprite.flip_x = false;
    }

    if pressed(&keyboard_input, Action::Up) {
        direction.y = 1.;
    } else if pressed(&keyboard_input, Action::Down) {
        direction.y = -1.;
    }

    if pressed(&keyboard_input, Action::Attack) {
        let hor = if sprite.flip_x { 1. } else { -1. };
        let ver = if direction.y != 0. { direction.y } else { 1. };
        commands.spawn(ProjectileBundle::new(
            transform.translation.xy(),
            Vec2::new(hor, ver),
        ));
    }

    direction = direction.normalize_or_zero();
    let movement = direction * dt;
    let next = transform.translation.xy() + movement;
    if !geometry.in_bounds(&next) {
        return;
    }
    transform.translation = next.extend(0.);
    hitbox.0.translate_by(movement);
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, move_player)
            .add_systems(Update, move_projectile);
    }
}
