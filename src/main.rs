use rand::RngExt;
use raylib::prelude::*;

struct Player {
    rect: Rectangle,
    color: Color,
}

struct Block {
    rect: Rectangle,
    color: Color,
    health: i32,
    alive: bool,
}

struct Ball {
    center: Vector2,
    radius: f32,
    vel: Vector2,
    color: Color,
}

const WND_WIDTH: i32 = 1080;
const WND_HEIGHT: i32 = 720;
const WND_CENTER_X: f32 = WND_WIDTH as f32 / 2.0;

const PLAYER_WIDTH: f32 = 150.0;
const PLAYER_HEIGHT: f32 = 20.0;

const BALL_RADIUS: f32 = 10.0;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WND_WIDTH, WND_HEIGHT)
        .title("No Breakout!!!")
        .build();

    let mut rng = rand::rng();

    let mut blocks: Vec<Block> = {
        let gap = 2.0;
        let cols = 8.0;
        let rows = 5.0;
        let width = 100.0;
        let height = 50.0;
        let grid_width = width * cols + (gap * (cols - 1.0));

        let mut res = Vec::new();

        for c in 0..cols as i32 {
            for r in 0..rows as i32 {
                let block = Block {
                    alive: true,
                    health: 255,
                    rect: Rectangle {
                        x: (WND_CENTER_X - grid_width / 2.0) + c as f32 * (width + gap),
                        y: r as f32 * (height + gap),
                        width: width,
                        height: height,
                    },

                    color: Color::ORANGERED,
                };

                res.push(block);
            }
        }
        res
    };

    let mut player = Player {
        rect: Rectangle {
            x: WND_CENTER_X - (PLAYER_WIDTH / 2.0),
            y: WND_HEIGHT as f32 - PLAYER_HEIGHT,
            width: PLAYER_WIDTH,
            height: PLAYER_HEIGHT,
        },
        color: Color::GOLDENROD,
    };

    let mut balls = vec![{
        Ball {
            radius: BALL_RADIUS,
            center: Vector2 {
                x: WND_CENTER_X,
                y: WND_HEIGHT as f32 - PLAYER_HEIGHT - BALL_RADIUS,
            },
            vel: Vector2 {
                x: 300.0,
                y: -300.0,
            },
            color: Color::BLACK,
        }
    }];

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        let speed = 1000.0;
        // move player
        if rl.is_key_down(KeyboardKey::KEY_LEFT) {
            player.rect.x -= speed * dt;
        } else if rl.is_key_down(KeyboardKey::KEY_RIGHT) {
            player.rect.x += speed * dt;
        }

        player.rect.x = player
            .rect
            .x
            .clamp(0.0, WND_WIDTH as f32 - player.rect.width);

        // move balls
        for b in &mut balls {
            b.center.x += b.vel.x * dt;
            b.center.y += b.vel.y * dt;

            // left wall
            if b.center.x - b.radius <= 0.0 {
                b.center.x = b.radius;
                b.vel.x *= -1.0;
            }

            // right wall
            if b.center.x + b.radius >= WND_WIDTH as f32 {
                b.center.x = WND_WIDTH as f32 - b.radius;
                b.vel.x *= -1.0;
            }

            // top wall
            if b.center.y - b.radius <= 0.0 {
                b.center.y = b.radius;
                b.vel.y *= -1.0;
            }

            // bottom wall
            if b.center.y + b.radius >= WND_HEIGHT as f32 {
                b.center.y = WND_HEIGHT as f32 - b.radius;
                b.vel.y *= -1.0;
            }
        }

        // detect collision
        {
            for b in &mut balls {
                if player.rect.check_collision_circle_rec(b.center, b.radius) {
                    let paddle_center = player.rect.x + player.rect.width / 2.0;

                    let distance = b.center.x - paddle_center;

                    let normalized = distance / (player.rect.width / 2.0);

                    b.vel.x = normalized * 500.0;
                    b.vel.y = -b.vel.y.abs();
                }

                for bl in &mut blocks {
                    if !bl.alive {
                        continue;
                    }

                    if bl.rect.check_collision_circle_rec(b.center, b.radius) {
                        bl.color = rcolor(
                            rng.random_range(100..=255),
                            rng.random_range(100..=255),
                            rng.random_range(100..=255),
                            255,
                        );

                        let overlap = Rectangle {
                            x: b.center.x - b.radius,
                            y: b.center.y - b.radius,
                            width: b.radius * 2.0,
                            height: b.radius * 2.0,
                        };

                        if let Some(o) = overlap.get_collision_rec(&bl.rect) {
                            bl.health -= 100;

                            if o.width < o.height {
                                // horizontal collision
                                b.vel.x *= -1.0;

                                if b.center.x < bl.rect.x + bl.rect.width / 2.0 {
                                    b.center.x -= o.width;
                                } else {
                                    b.center.x += o.width;
                                }
                            } else {
                                // vertical collision
                                b.vel.y *= -1.0;

                                if b.center.y < bl.rect.y + bl.rect.height / 2.0 {
                                    b.center.y -= o.height;
                                } else {
                                    b.center.y += o.height;
                                }
                            }
                        }

                        if bl.health <= 0 {
                            bl.alive = false;
                        }
                    }
                }
            }
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        for b in &blocks {
            if !b.alive {
                continue;
            }
            d.draw_rectangle(
                b.rect.x as i32,
                b.rect.y as i32,
                b.rect.width as i32,
                b.rect.height as i32,
                b.color,
            );
        }

        d.draw_rectangle(
            player.rect.x as i32,
            player.rect.y as i32,
            player.rect.width as i32,
            player.rect.height as i32,
            player.color,
        );

        for b in &balls {
            d.draw_circle(b.center.x as i32, b.center.y as i32, b.radius, b.color);
        }
    }
}
