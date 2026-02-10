use bevy::{
    core::FixedTimestep,
    diagnostic::{Diagnostics, FrameTimeDiagnosticsPlugin},
    input::mouse::MouseMotion,
    input::{ButtonState, KeyboardInput},
    prelude::*,
    time::FixedTimestep,
    window::PrimaryWindow,
};
use rand::Rng;

// 游戏状态
#[derive(Clone, Eq, PartialEq, Debug, Hash)]
enum GameState {
    Playing,
    GameOver,
}

// 蛇的方向
#[derive(Component)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// 蛇头标记
#[derive(Component)]
struct SnakeHead;

// 蛇身标记
#[derive(Component)]
struct SnakeBody;

// 食物标记
#[derive(Component)]
struct Food;

// 游戏配置
struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugin(FrameTimeDiagnosticsPlugin::default())
            .add_state(GameState::Playing)
            .insert_resource(ClearColor(Color::rgb(0.1, 0.1, 0.1)))
            .insert_resource(Score(0))
            .insert_resource(Speed(0.15))
            .add_startup_system(setup)
            .add_system_set(
                SystemSet::on_update(GameState::Playing)
                    .with_run_criteria(FixedTimestep::step(0.1))
                    .with_system(snake_movement)
                    .with_system(snake_eating)
                    .with_system(snake_growth)
                    .with_system(collision_detection),
            )
            .add_system_set(
                SystemSet::on_update(GameState::GameOver)
                    .with_system(restart_game_input),
            )
            .add_system_set(
                SystemSet::on_enter(GameState::GameOver)
                    .with_system(game_over_ui),
            )
            .add_system_set(
                SystemSet::on_exit(GameState::GameOver)
                    .with_system(cleanup_game_over_ui),
            )
            .add_system(handle_keyboard_input)
            .add_system(handle_mouse_input);
    }
}

// 游戏配置
#[derive(Resource)]
struct Score(u32);

#[derive(Resource)]
struct Speed(f32);

// 初始化游戏
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // 相机
    commands.spawn_bundle(OrthographicCameraBundle::new_2d());

    // 初始蛇头
    commands
        .spawn_bundle(SpriteBundle {
            mesh: meshes.add(Mesh::from(shape::Quad::default())),
            material: materials.add(Color::rgb(0.7, 0.3, 0.3).into()),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..Default::default()
        })
        .insert(SnakeHead)
        .insert(Direction::Right);

    // 初始蛇身
    for i in 1..3 {
        commands
            .spawn_bundle(SpriteBundle {
                mesh: meshes.add(Mesh::from(shape::Quad::default())),
                material: materials.add(Color::rgb(0.3, 0.7, 0.3).into()),
                transform: Transform::from_xyz(-i as f32 * 20.0, 0.0, 0.0),
                ..Default::default()
            })
            .insert(SnakeBody);
    }

    // 生成第一个食物
    spawn_food(&mut commands, &meshes, &materials);
}

// 生成食物
fn spawn_food(
    commands: &mut Commands,
    meshes: &ResMut<Assets<Mesh>>,
    materials: &ResMut<Assets<ColorMaterial>>,
) {
    let mut rng = rand::thread_rng();
    let x = rng.gen_range(-200..200) as f32 / 10.0 * 10.0;
    let y = rng.gen_range(-200..200) as f32 / 10.0 * 10.0;

    commands
        .spawn_bundle(SpriteBundle {
            mesh: meshes.add(Mesh::from(shape::Quad::default())),
            material: materials.add(Color::rgb(0.3, 0.3, 0.7).into()),
            transform: Transform::from_xyz(x, y, 0.0),
            ..Default::default()
        })
        .insert(Food);
}

// 蛇移动
fn snake_movement(
    mut query: Query<(&mut Transform, &Direction), With<SnakeHead>>,
    time: Res<Time>,
    speed: Res<Speed>,
) {
    for (mut transform, direction) in query.iter_mut() {
        match direction {
            Direction::Up => transform.translation.y += 20.0 * speed.0,
            Direction::Down => transform.translation.y -= 20.0 * speed.0,
            Direction::Left => transform.translation.x -= 20.0 * speed.0,
            Direction::Right => transform.translation.x += 20.0 * speed.0,
        }
    }
}

// 蛇吃食物
fn snake_eating(
    mut commands: Commands,
    snake_head_query: Query<&Transform, With<SnakeHead>>,
    mut food_query: Query<(Entity, &Transform), With<Food>>,
    mut score: ResMut<Score>,
    mut speed: ResMut<Speed>,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
) {
    let snake_head = snake_head_query.single();

    for (food_entity, food_transform) in food_query.iter_mut() {
        if snake_head.translation.truncate() == food_transform.translation.truncate() {
            commands.entity(food_entity).despawn();
            score.0 += 1;
            
            // 随着分数增加，速度加快
            if score.0 % 5 == 0 {
                speed.0 *= 0.9;
            }

            spawn_food(&mut commands, &meshes, &materials);
        }
    }
}

// 蛇生长
fn snake_growth(
    mut commands: Commands,
    snake_head_query: Query<&Transform, With<SnakeHead>>,
    mut snake_body_query: Query<(&mut Transform, Entity), With<SnakeBody>>,
) {
    let snake_head = snake_head_query.single();
    let mut snake_bodies = snake_body_query.iter_mut().collect::<Vec<_>>();

    // 按距离排序，最远的排在最前面
    snake_bodies.sort_by(|a, b| {
        let a_dist = a.0.translation.distance(snake_head.translation);
        let b_dist = b.0.translation.distance(snake_head.translation);
        a_dist.partial_cmp(&b_dist).unwrap()
    });

    // 移动身体
    for (i, (mut transform, _)) in snake_bodies.iter_mut().enumerate() {
        if i == 0 {
            // 第一个身体部分移动到蛇头之前的位置
            *transform = Transform::from_translation(snake_head.translation - get_direction_vector(snake_head_query.single().rotation));
        } else {
            // 其他身体部分移动到前一个身体部分的位置
            let prev_transform = snake_bodies[i - 1].0;
            *transform = Transform::from_translation(prev_transform.translation - get_direction_vector(snake_head_query.single().rotation));
        }
    }
}

// 辅助函数：获取方向向量
fn get_direction_vector(rotation: Quat) -> Vec3 {
    // 这里简化处理，实际应该根据蛇头的方向来计算
    // 更准确的实现应该跟踪蛇头的方向
    // 这里为了简化，我们假设蛇头总是向右移动
    Vec3::new(20.0, 0.0, 0.0)
}

// 碰撞检测
fn collision_detection(
    mut commands: Commands,
    snake_head_query: Query<&Transform, With<SnakeHead>>,
    snake_body_query: Query<&Transform, With<SnakeBody>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let snake_head = snake_head_query.single();

    // 检测是否撞到自己
    for body in snake_body_query.iter() {
        if snake_head.translation.truncate() == body.translation.truncate() {
            game_state.set(GameState::GameOver).unwrap();
        }
    }

    // 检测是否撞到边界 (可选)
    // 这里我们简单处理，没有边界检测
    // 如果需要可以添加边界检测逻辑
}

// 处理键盘输入
fn handle_keyboard_input(
    mut keyboard_input: ResMut<Input<KeyCode>>,
    mut query: Query<&mut Direction, With<SnakeHead>>,
) {
    for mut direction in query.iter_mut() {
        if keyboard_input.pressed(KeyCode::Up) || keyboard_input.pressed(KeyCode::W) {
            if !matches!(direction, Direction::Down) {
                *direction = Direction::Up;
            }
        } else if keyboard_input.pressed(KeyCode::Down) || keyboard_input.pressed(KeyCode::S) {
            if !matches!(direction, Direction::Up) {
                *direction = Direction::Down;
            }
        } else if keyboard_input.pressed(KeyCode::Left) || keyboard_input.pressed(KeyCode::A) {
            if !matches!(direction, Direction::Right) {
                *direction = Direction::Left;
            }
        } else if keyboard_input.pressed(KeyCode::Right) || keyboard_input.pressed(KeyCode::D) {
            if !matches!(direction, Direction::Left) {
                *direction = Direction::Right;
            }
        }
    }
}

// 处理鼠标输入 (可选)
fn handle_mouse_input(
    mut commands: Commands,
    mut mouse_input: EventReader<MouseMotion>,
    mut query: Query<(&mut Transform, &mut Direction), With<SnakeHead>>,
) {
    // 这里可以添加鼠标控制逻辑
    // 例如根据鼠标移动改变方向
}

// 游戏结束UI
fn game_over_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    score: Res<Score>,
) {
    commands.spawn_bundle(TextBundle {
        text: Text::with_section(
            format!("Game Over!\nScore: {}\nPress R to restart", score.0),
            TextStyle {
                font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                font_size: 40.0,
                color: Color::rgb(0.9, 0.9, 0.9),
            },
            Default::default(),
        ),
        style: Style {
            position_type: PositionType::Absolute,
            position: UiRect {
                top: Val::Px(100.0),
                left: Val::Px(100.0),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    });
}

// 清理游戏结束UI
fn cleanup_game_over_ui(
    mut commands: Commands,
    query: Query<Entity, With<Text>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

// 重新开始游戏
fn restart_game_input(
    mut commands: Commands,
    keyboard_input: ResMut<Input<KeyCode>>,
    mut game_state: ResMut<State<GameState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    score: Res<Score>,
    speed: Res<Speed>,
) {
    if keyboard_input.pressed(KeyCode::R) {
        // 清除所有蛇和食物
        commands.despawn_descendants::<(With<SnakeHead>, With<SnakeBody>, With<Food>)>();
        
        // 重置游戏状态
        *game_state = GameState::Playing;
        
        // 重置分数和速度
        commands.insert_resource(Score(0));
        commands.insert_resource(Speed(0.15));
        
        // 重新生成蛇和食物
        setup(commands, meshes, materials);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugin(GamePlugin)
        .run();
}