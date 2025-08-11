use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use std::f32::consts::PI;

// ═══════════════════════════════════════════════════════════════════════════════
//                                CONSTANTS
// ═══════════════════════════════════════════════════════════════════════════════

const CAMERA_SPEED: f32 = 15.0;
const CAMERA_HEIGHT: f32 = 20.0;
const CAMERA_DISTANCE: f32 = 25.0;

const GRID_SIZE: i32 = 15;
const TILE_SIZE: f32 = 2.0;

const ENEMY_SPAWN_INTERVAL: f32 = 1.8;
const ENEMY_SPEED: f32 = 3.0;
const ENEMY_HEALTH: i32 = 80;
const ENEMY_REWARD: i32 = 15;

const TOWER_RANGE: f32 = 6.0;
const TOWER_DAMAGE: i32 = 30;
const TOWER_COOLDOWN: f32 = 0.8;
const TOWER_COST: i32 = 60;

const PROJECTILE_SPEED: f32 = 12.0;

const CASTLE_MAX_HEALTH: i32 = 1000;
const CASTLE_POSITION: Vec3 = Vec3::new(0.0, 1.0, 15.0);

// ═══════════════════════════════════════════════════════════════════════════════
//                                COMPONENTS
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Component)]
struct Castle {
    health: i32,
    max_health: i32,
}

#[derive(Component)]
struct Enemy {
    health: i32,
    max_health: i32,
    speed: f32,
    path_progress: f32,
    reward: i32,
}

#[derive(Component)]
struct Tower {
    range: f32,
    damage: i32,
    cooldown: f32,
    max_cooldown: f32,
}

#[derive(Component)]
struct Projectile {
    target_entity: Entity,
    damage: i32,
    speed: f32,
}

#[derive(Component)]
struct GridTile {
    position: IVec2,
    occupied: bool,
    buildable: bool,
}

#[derive(Component)]
struct CameraController {
    target: Vec3,
    angle: f32,
}

#[derive(Component)]
struct DamageText {
    lifetime: f32,
    velocity: Vec3,
}

// UI Components
#[derive(Component)]
struct HealthText;

#[derive(Component)]
struct MoneyText;

#[derive(Component)]
struct WaveText;

#[derive(Component)]
struct InstructionsText;

#[derive(Component)]
struct GameInfoPanel;

#[derive(Component)]
struct TowerInfoPanel;

#[derive(Component)]
struct ControlsPanel;

// ═══════════════════════════════════════════════════════════════════════════════
//                                RESOURCES
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Resource)]
struct GameState {
    money: i32,
    wave: i32,
    enemies_in_wave: i32,
    enemies_spawned: i32,
    game_over: bool,
}

#[derive(Resource)]
struct EnemySpawnTimer(Timer);

#[derive(Resource)]
struct EnemyPath(Vec<Vec3>);

#[derive(Resource)]
struct GameAssets {
    tower_mesh: Handle<Mesh>,
    enemy_mesh: Handle<Mesh>,
    castle_mesh: Handle<Mesh>,
    projectile_mesh: Handle<Mesh>,
    ground_mesh: Handle<Mesh>,

    tower_material: Handle<StandardMaterial>,
    enemy_material: Handle<StandardMaterial>,
    castle_material: Handle<StandardMaterial>,
    projectile_material: Handle<StandardMaterial>,
    ground_material: Handle<StandardMaterial>,
    path_material: Handle<StandardMaterial>,
}

// ═══════════════════════════════════════════════════════════════════════════════
//                                MAIN FUNCTION
// ═══════════════════════════════════════════════════════════════════════════════

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Castle Defense 3D".into(),
                resolution: (1600.0, 900.0).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.1, 0.15, 0.2)))
        .insert_resource(GameState {
            money: 200,
            wave: 1,
            enemies_in_wave: 8,
            enemies_spawned: 0,
            game_over: false,
        })
        .insert_resource(EnemySpawnTimer(Timer::from_seconds(
            ENEMY_SPAWN_INTERVAL,
            TimerMode::Repeating,
        )))
        .add_systems(Startup, (setup_scene, setup_ui))
        .add_systems(
            Update,
            (
                camera_controller_system,
                tower_placement_system,
                enemy_spawner_system,
                enemy_movement_system,
                tower_shooting_system,
                projectile_movement_system,
                collision_system,
                update_ui_system,
                input_system,
                cleanup_system,
                damage_text_system,
            ),
        )
        .run();
}

// ═══════════════════════════════════════════════════════════════════════════════
//                                SETUP SYSTEMS
// ═══════════════════════════════════════════════════════════════════════════════

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Create meshes
    let tower_mesh = meshes.add(Cylinder::new(0.6, 2.0));
    let enemy_mesh = meshes.add(Capsule3d::new(0.4, 1.2));
    let castle_mesh = meshes.add(Cuboid::new(4.0, 3.0, 4.0));
    let projectile_mesh = meshes.add(Sphere::new(0.15));
    let ground_mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(TILE_SIZE * 0.95, TILE_SIZE * 0.95),
    );

    // Create materials
    let tower_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.5, 0.9),
        metallic: 0.8,
        ..default()
    });

    let enemy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.3, 0.2),
        ..default()
    });

    let castle_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.7, 0.5, 0.3),
        metallic: 0.1,
        ..default()
    });

    let projectile_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 1.0, 0.2),
        emissive: Color::srgb(0.8, 0.8, 0.0).into(),
        ..default()
    });

    let ground_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.6, 0.2),
        ..default()
    });

    let path_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.5, 0.4, 0.3),
        ..default()
    });

    // Store assets
    commands.insert_resource(GameAssets {
        tower_mesh: tower_mesh.clone(),
        enemy_mesh: enemy_mesh.clone(),
        castle_mesh: castle_mesh.clone(),
        projectile_mesh: projectile_mesh.clone(),
        ground_mesh: ground_mesh.clone(),
        tower_material: tower_material.clone(),
        enemy_material: enemy_material.clone(),
        castle_material: castle_material.clone(),
        projectile_material: projectile_material.clone(),
        ground_material: ground_material.clone(),
        path_material: path_material.clone(),
    });

    // Create enemy path
    let path = vec![
        Vec3::new(-12.0, 0.0, -12.0),
        Vec3::new(-6.0, 0.0, -12.0),
        Vec3::new(-6.0, 0.0, -6.0),
        Vec3::new(6.0, 0.0, -6.0),
        Vec3::new(6.0, 0.0, 6.0),
        Vec3::new(-3.0, 0.0, 6.0),
        Vec3::new(-3.0, 0.0, 12.0),
        CASTLE_POSITION,
    ];
    commands.insert_resource(EnemyPath(path.clone()));

    // Create ground grid
    for x in -GRID_SIZE..=GRID_SIZE {
        for z in -GRID_SIZE..=GRID_SIZE {
            let position = Vec3::new(x as f32 * TILE_SIZE, 0.0, z as f32 * TILE_SIZE);
            let is_path = path.iter().any(|p| p.distance(position) < TILE_SIZE * 0.7);

            let material = if is_path {
                path_material.clone()
            } else {
                ground_material.clone()
            };

            commands.spawn((
                PbrBundle {
                    mesh: ground_mesh.clone(),
                    material,
                    transform: Transform::from_translation(position),
                    ..default()
                },
                GridTile {
                    position: IVec2::new(x, z),
                    occupied: false,
                    buildable: !is_path,
                },
            ));
        }
    }

    // Spawn castle
    commands.spawn((
        PbrBundle {
            mesh: castle_mesh,
            material: castle_material,
            transform: Transform::from_translation(CASTLE_POSITION),
            ..default()
        },
        Castle {
            health: CASTLE_MAX_HEALTH,
            max_health: CASTLE_MAX_HEALTH,
        },
    ));

    // Setup camera
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, CAMERA_HEIGHT, CAMERA_DISTANCE)
                .looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        CameraController {
            target: Vec3::ZERO,
            angle: 0.0,
        },
    ));

    // Setup lighting
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            shadows_enabled: true,
            illuminance: 20000.0,
            ..default()
        },
        transform: Transform {
            translation: Vec3::new(0.0, 25.0, 5.0),
            rotation: Quat::from_rotation_x(-PI / 3.0),
            ..default()
        },
        ..default()
    });

    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
    });
}

fn setup_ui(mut commands: Commands) {
    // Root UI container
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            // Top UI bar with gradient background
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(25.0)),
                        border: UiRect::bottom(Val::Px(3.0)),
                        ..default()
                    },
                    background_color: Color::srgba(0.05, 0.1, 0.15, 0.95).into(),
                    border_color: Color::srgb(0.3, 0.5, 0.7).into(),
                    ..default()
                })
                .with_children(|parent| {
                    // Left side - Health with icon-style display
                    parent
                        .spawn(NodeBundle {
                            style: Style {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Start,
                                ..default()
                            },
                            ..default()
                        })
                        .with_children(|parent| {
                            parent.spawn(TextBundle::from_section(
                                "🏰 CASTLE",
                                TextStyle {
                                    font_size: 20.0,
                                    color: Color::srgb(0.7, 0.7, 0.7),
                                    ..default()
                                },
                            ));
                            parent.spawn((
                                TextBundle::from_section(
                                    "HP: 1000/1000",
                                    TextStyle {
                                        font_size: 32.0,
                                        color: Color::srgb(0.2, 1.0, 0.2),
                                        ..default()
                                    },
                                ),
                                HealthText,
                            ));
                        });

                    // Center - Wave information
                    parent
                        .spawn(NodeBundle {
                            style: Style {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ..default()
                        })
                        .with_children(|parent| {
                            parent.spawn(TextBundle::from_section(
                                "⚔️ BATTLE STATUS",
                                TextStyle {
                                    font_size: 20.0,
                                    color: Color::srgb(0.7, 0.7, 0.7),
                                    ..default()
                                },
                            ));
                            parent.spawn((
                                TextBundle::from_section(
                                    "Wave: 1 (8 enemies)",
                                    TextStyle {
                                        font_size: 32.0,
                                        color: Color::srgb(0.3, 0.8, 1.0),
                                        ..default()
                                    },
                                ),
                                WaveText,
                            ));
                        });

                    // Right side - Money with icon
                    parent
                        .spawn(NodeBundle {
                            style: Style {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::End,
                                ..default()
                            },
                            ..default()
                        })
                        .with_children(|parent| {
                            parent.spawn(TextBundle::from_section(
                                "💰 TREASURY",
                                TextStyle {
                                    font_size: 20.0,
                                    color: Color::srgb(0.7, 0.7, 0.7),
                                    ..default()
                                },
                            ));
                            parent.spawn((
                                TextBundle::from_section(
                                    "$200",
                                    TextStyle {
                                        font_size: 32.0,
                                        color: Color::srgb(1.0, 0.8, 0.1),
                                        ..default()
                                    },
                                ),
                                MoneyText,
                            ));
                        });
                });
        });

    // Right side info panel
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(20.0),
                    top: Val::Px(120.0),
                    width: Val::Px(300.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(20.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    row_gap: Val::Px(15.0),
                    ..default()
                },
                background_color: Color::srgba(0.0, 0.0, 0.0, 0.85).into(),
                border_color: Color::srgb(0.4, 0.6, 0.8).into(),
                ..default()
            },
            GameInfoPanel,
        ))
        .with_children(|parent| {
            // Panel title
            parent.spawn(TextBundle::from_section(
                "🎮 GAME INFO",
                TextStyle {
                    font_size: 24.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ));

            // Controls section
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn(TextBundle::from_section(
                        "🎯 CONTROLS:",
                        TextStyle {
                            font_size: 18.0,
                            color: Color::srgb(0.8, 0.8, 0.2),
                            ..default()
                        },
                    ));
                    parent.spawn(TextBundle::from_section(
                        "• Left Click: Build Tower\n• A/D Keys: Rotate Camera\n• SPACE: Add $100 (cheat)\n• ESC: Quit Game",
                        TextStyle {
                            font_size: 16.0,
                            color: Color::srgb(0.9, 0.9, 0.9),
                            ..default()
                        },
                    ));
                });

            // Tower info section
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn(TextBundle::from_section(
                        "🗼 TOWER STATS:",
                        TextStyle {
                            font_size: 18.0,
                            color: Color::srgb(0.2, 0.8, 0.8),
                            ..default()
                        },
                    ));
                    parent.spawn(TextBundle::from_section(
                        "• Cost: $60\n• Damage: 30 HP\n• Range: 6 units\n• Fire Rate: 1.25/sec",
                        TextStyle {
                            font_size: 16.0,
                            color: Color::srgb(0.9, 0.9, 0.9),
                            ..default()
                        },
                    ));
                });

            // Enemy info section
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn(TextBundle::from_section(
                        "👹 ENEMY INFO:",
                        TextStyle {
                            font_size: 18.0,
                            color: Color::srgb(0.8, 0.2, 0.2),
                            ..default()
                        },
                    ));
                    parent.spawn(TextBundle::from_section(
                        "• Base HP: 80\n• Reward: $15\n• Castle Damage: 60\n• Gets stronger each wave",
                        TextStyle {
                            font_size: 16.0,
                            color: Color::srgb(0.9, 0.9, 0.9),
                            ..default()
                        },
                    ));
                });
        });

    // Bottom left strategy tips panel
    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                bottom: Val::Px(20.0),
                width: Val::Px(320.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                row_gap: Val::Px(12.0),
                ..default()
            },
            background_color: Color::srgba(0.0, 0.0, 0.0, 0.85).into(),
            border_color: Color::srgb(0.2, 0.8, 0.2).into(),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                "💡 STRATEGY TIPS",
                TextStyle {
                    font_size: 22.0,
                    color: Color::srgb(0.2, 1.0, 0.2),
                    ..default()
                },
            ));
            parent.spawn(TextBundle::from_section(
                "• Build towers on GREEN tiles only\n• Place towers near path curves\n• Early towers = more total damage\n• Save money for critical moments\n• Block chokepoints effectively",
                TextStyle {
                    font_size: 15.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ));
        });
}

// ═══════════════════════════════════════════════════════════════════════════════
//                                GAME SYSTEMS
// ═══════════════════════════════════════════════════════════════════════════════

fn camera_controller_system(
    mut camera_query: Query<(&mut Transform, &mut CameraController), With<Camera>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let (mut camera_transform, mut controller) = camera_query.single_mut();

    // Rotate camera with A/D keys
    if keyboard_input.pressed(KeyCode::KeyA) {
        controller.angle += CAMERA_SPEED * time.delta_seconds() / 10.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        controller.angle -= CAMERA_SPEED * time.delta_seconds() / 10.0;
    }

    // Update camera position in orbit around target
    let offset = Vec3::new(
        controller.angle.sin() * CAMERA_DISTANCE,
        CAMERA_HEIGHT,
        controller.angle.cos() * CAMERA_DISTANCE,
    );

    camera_transform.translation = controller.target + offset;
    camera_transform.look_at(controller.target, Vec3::Y);
}

fn tower_placement_system(
    mut commands: Commands,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut game_state: ResMut<GameState>,
    mut grid_query: Query<(&mut GridTile, &Transform), Without<Tower>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    assets: Res<GameAssets>,
) {
    if !mouse_input.just_pressed(MouseButton::Left) || game_state.money < TOWER_COST {
        return;
    }

    let window = windows.single();
    let (camera, camera_transform) = camera_query.single();

    if let Some(cursor_position) = window.cursor_position() {
        if let Some(ray) = camera.viewport_to_world(camera_transform, cursor_position) {
            // Find intersection with ground plane (y = 0)
            if ray.direction.y < 0.0 {
                let t = -ray.origin.y / ray.direction.y;
                let intersection = ray.origin + ray.direction * t;

                // Find nearest grid tile
                for (mut tile, transform) in grid_query.iter_mut() {
                    if !tile.buildable || tile.occupied {
                        continue;
                    }

                    let distance = transform.translation.distance(intersection);
                    if distance < TILE_SIZE * 0.5 {
                        // Build tower
                        commands.spawn((
                            PbrBundle {
                                mesh: assets.tower_mesh.clone(),
                                material: assets.tower_material.clone(),
                                transform: Transform::from_translation(
                                    transform.translation + Vec3::new(0.0, 1.0, 0.0),
                                ),
                                ..default()
                            },
                            Tower {
                                range: TOWER_RANGE,
                                damage: TOWER_DAMAGE,
                                cooldown: 0.0,
                                max_cooldown: TOWER_COOLDOWN,
                            },
                        ));

                        tile.occupied = true;
                        game_state.money -= TOWER_COST;
                        info!("Tower built! Money remaining: ${}", game_state.money);
                        break;
                    }
                }
            }
        }
    }
}

fn enemy_spawner_system(
    mut commands: Commands,
    time: Res<Time>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    mut game_state: ResMut<GameState>,
    path: Res<EnemyPath>,
    assets: Res<GameAssets>,
) {
    spawn_timer.0.tick(time.delta());

    if spawn_timer.0.finished() && game_state.enemies_spawned < game_state.enemies_in_wave {
        // Calculate enemy health based on wave
        let enemy_health = (ENEMY_HEALTH as f32 * (1.0 + game_state.wave as f32 * 0.15)) as i32;

        commands.spawn((
            PbrBundle {
                mesh: assets.enemy_mesh.clone(),
                material: assets.enemy_material.clone(),
                transform: Transform::from_translation(path.0[0] + Vec3::new(0.0, 0.6, 0.0)),
                ..default()
            },
            Enemy {
                health: enemy_health,
                max_health: enemy_health,
                speed: ENEMY_SPEED,
                path_progress: 0.0,
                reward: ENEMY_REWARD,
            },
        ));

        game_state.enemies_spawned += 1;

        // Start next wave when current wave is complete
        if game_state.enemies_spawned >= game_state.enemies_in_wave {
            game_state.wave += 1;
            game_state.enemies_in_wave = (8.0 * (1.2_f32.powi(game_state.wave - 1))) as i32;
            game_state.enemies_spawned = 0;
            info!(
                "Wave {} starting with {} enemies!",
                game_state.wave, game_state.enemies_in_wave
            );
        }
    }
}

fn enemy_movement_system(
    mut enemy_query: Query<(&mut Transform, &mut Enemy)>,
    path: Res<EnemyPath>,
    time: Res<Time>,
) {
    for (mut transform, mut enemy) in enemy_query.iter_mut() {
        let path_len = path.0.len() as f32 - 1.0;
        enemy.path_progress += enemy.speed * time.delta_seconds() / (path_len * TILE_SIZE);
        enemy.path_progress = enemy.path_progress.clamp(0.0, 1.0);

        // Interpolate position along path
        let scaled_progress = enemy.path_progress * path_len;
        let segment_index = scaled_progress.floor() as usize;
        let segment_progress = scaled_progress.fract();

        if segment_index < path.0.len() - 1 {
            let start = path.0[segment_index];
            let end = path.0[segment_index + 1];
            let position = start.lerp(end, segment_progress);
            transform.translation = position + Vec3::new(0.0, 0.6, 0.0);

            // Face movement direction
            let direction = (end - start).normalize();
            if direction.length() > 0.1 {
                transform.look_to(direction, Vec3::Y);
            }
        }
    }
}

fn tower_shooting_system(
    mut commands: Commands,
    mut tower_query: Query<(&mut Tower, &Transform), Without<Enemy>>,
    enemy_query: Query<(Entity, &Transform), (With<Enemy>, Without<Tower>)>,
    time: Res<Time>,
    assets: Res<GameAssets>,
) {
    for (mut tower, tower_transform) in tower_query.iter_mut() {
        tower.cooldown -= time.delta_seconds();

        if tower.cooldown <= 0.0 {
            // Find closest enemy entity for targeting
            let mut closest_enemy_entity: Option<Entity> = None;
            let mut closest_distance = f32::MAX;

            for (enemy_entity, enemy_transform) in enemy_query.iter() {
                let distance = tower_transform
                    .translation
                    .distance(enemy_transform.translation);
                if distance <= tower.range && distance < closest_distance {
                    closest_distance = distance;
                    closest_enemy_entity = Some(enemy_entity);
                }
            }

            // Shoot at closest enemy
            if let Some(target_entity) = closest_enemy_entity {
                commands.spawn((
                    PbrBundle {
                        mesh: assets.projectile_mesh.clone(),
                        material: assets.projectile_material.clone(),
                        transform: Transform::from_translation(
                            tower_transform.translation + Vec3::new(0.0, 1.5, 0.0),
                        ),
                        ..default()
                    },
                    Projectile {
                        target_entity,
                        damage: tower.damage,
                        speed: PROJECTILE_SPEED,
                    },
                ));

                tower.cooldown = tower.max_cooldown;
            }
        }
    }
}

fn projectile_movement_system(
    mut commands: Commands,
    mut projectile_query: Query<(Entity, &mut Transform, &Projectile)>,
    enemy_query: Query<&Transform, (With<Enemy>, Without<Projectile>)>,
    time: Res<Time>,
) {
    for (entity, mut transform, projectile) in projectile_query.iter_mut() {
        // Try to track the target enemy
        if let Ok(target_transform) = enemy_query.get(projectile.target_entity) {
            let target_pos = target_transform.translation + Vec3::new(0.0, 0.6, 0.0);
            let direction = (target_pos - transform.translation).normalize();
            let movement = direction * projectile.speed * time.delta_seconds();
            transform.translation += movement;

            // Face the direction of movement
            if direction.length() > 0.1 {
                transform.look_to(direction, Vec3::Y);
            }
        } else {
            // Target is gone, remove projectile
            commands.entity(entity).despawn();
            continue;
        }

        // Remove projectile if it's too far away
        if transform.translation.length() > 50.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn collision_system(
    mut commands: Commands,
    mut enemy_query: Query<(Entity, &mut Enemy, &Transform)>,
    mut castle_query: Query<&mut Castle>,
    projectile_query: Query<(Entity, &Projectile, &Transform), Without<Enemy>>,
    mut game_state: ResMut<GameState>,
) {
    // Projectile-Enemy collisions
    let mut enemies_to_despawn: Vec<(Entity, i32)> = Vec::new();

    for (projectile_entity, projectile, projectile_transform) in projectile_query.iter() {
        for (enemy_entity, mut enemy, enemy_transform) in enemy_query.iter_mut() {
            // Only check collision with the projectile's target
            if enemy_entity == projectile.target_entity {
                let distance = projectile_transform
                    .translation
                    .distance(enemy_transform.translation);
                if distance < 1.0 {
                    enemy.health -= projectile.damage;
                    commands.entity(projectile_entity).despawn();

                    // Spawn damage text
                    commands.spawn((
                        TextBundle {
                            text: Text::from_section(
                                format!("-{}", projectile.damage),
                                TextStyle {
                                    font_size: 24.0,
                                    color: Color::srgb(1.0, 0.3, 0.3),
                                    ..default()
                                },
                            ),
                            style: Style {
                                position_type: PositionType::Absolute,
                                ..default()
                            },
                            ..default()
                        },
                        DamageText {
                            lifetime: 1.2,
                            velocity: Vec3::new(0.0, 3.0, 0.0),
                        },
                    ));

                    if enemy.health <= 0
                        && !enemies_to_despawn.iter().any(|(e, _)| *e == enemy_entity)
                    {
                        enemies_to_despawn.push((enemy_entity, enemy.reward));
                    }
                    break;
                }
            }
        }
    }

    // Despawn defeated enemies and award money
    for (enemy_entity, reward) in enemies_to_despawn {
        commands.entity(enemy_entity).despawn();
        game_state.money += reward;
        info!("Enemy defeated! +${}", reward);
    }

    // Enemy-Castle collisions
    if let Ok(mut castle) = castle_query.get_single_mut() {
        for (enemy_entity, _enemy, enemy_transform) in enemy_query.iter() {
            let distance = enemy_transform.translation.distance(CASTLE_POSITION);
            if distance < 3.0 {
                castle.health -= 60;
                commands.entity(enemy_entity).despawn();
                warn!("Castle under attack! Health: {}", castle.health);

                if castle.health <= 0 {
                    game_state.game_over = true;
                    error!("GAME OVER! Castle destroyed!");
                }
                break;
            }
        }
    }
}

fn update_ui_system(
    mut health_text_query: Query<
        &mut Text,
        (With<HealthText>, Without<MoneyText>, Without<WaveText>),
    >,
    mut money_text_query: Query<
        &mut Text,
        (With<MoneyText>, Without<HealthText>, Without<WaveText>),
    >,
    mut wave_text_query: Query<
        &mut Text,
        (With<WaveText>, Without<HealthText>, Without<MoneyText>),
    >,
    castle_query: Query<&Castle>,
    game_state: Res<GameState>,
) {
    // Update health text with color coding
    if let Ok(mut text) = health_text_query.get_single_mut() {
        if let Ok(castle) = castle_query.get_single() {
            let health_percentage = castle.health as f32 / castle.max_health as f32;
            let health_color = if health_percentage > 0.7 {
                Color::srgb(0.2, 1.0, 0.2) // Green
            } else if health_percentage > 0.3 {
                Color::srgb(1.0, 0.8, 0.1) // Yellow
            } else {
                Color::srgb(1.0, 0.2, 0.2) // Red
            };

            text.sections[0].value = format!("HP: {}/{}", castle.health, castle.max_health);
            text.sections[0].style.color = health_color;
        }
    }

    // Update money text with better formatting
    if let Ok(mut text) = money_text_query.get_single_mut() {
        let money_color = if game_state.money >= TOWER_COST {
            Color::srgb(1.0, 0.8, 0.1) // Gold when can afford tower
        } else {
            Color::srgb(0.8, 0.4, 0.1) // Darker when can't afford
        };

        text.sections[0].value = format!("${}", game_state.money);
        text.sections[0].style.color = money_color;
    }

    // Update wave text with remaining enemies
    if let Ok(mut text) = wave_text_query.get_single_mut() {
        let remaining = game_state.enemies_in_wave - game_state.enemies_spawned;
        let wave_text = if remaining > 0 {
            format!("Wave: {} ({} left)", game_state.wave, remaining)
        } else {
            format!("Wave: {} (Next wave incoming!)", game_state.wave)
        };
        text.sections[0].value = wave_text;
    }
}

fn input_system(keyboard_input: Res<ButtonInput<KeyCode>>, mut game_state: ResMut<GameState>) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        info!("Quitting game...");
        std::process::exit(0);
    }

    if keyboard_input.just_pressed(KeyCode::Space) {
        game_state.money += 100;
        info!("Cheat: +$100");
    }
}

fn cleanup_system(
    mut commands: Commands,
    enemy_query: Query<(Entity, &Enemy)>,
    projectile_query: Query<(Entity, &Transform), With<Projectile>>,
) {
    // Remove enemies that reached the end
    for (entity, enemy) in enemy_query.iter() {
        if enemy.path_progress >= 0.95 {
            commands.entity(entity).despawn();
        }
    }

    // Remove projectiles that are too far away
    for (entity, transform) in projectile_query.iter() {
        if transform.translation.length() > 50.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn damage_text_system(
    mut commands: Commands,
    mut damage_text_query: Query<(Entity, &mut Transform, &mut DamageText)>,
    time: Res<Time>,
) {
    for (entity, mut transform, mut damage_text) in damage_text_query.iter_mut() {
        damage_text.lifetime -= time.delta_seconds();
        transform.translation += damage_text.velocity * time.delta_seconds();
        damage_text.velocity.y -= 8.0 * time.delta_seconds(); // Apply gravity

        if damage_text.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
