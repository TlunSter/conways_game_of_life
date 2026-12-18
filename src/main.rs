use macroquad::ui::{root_ui, widgets};
use macroquad::{input, prelude::*};

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 850;
const SCREEN_WIDTH: i32 = 600;
const SCREEN_HEIGHT: i32 = 600;
const CELL_SIZE: i32 = 15;
const GRID_WIDTH: i32 = SCREEN_WIDTH / CELL_SIZE;
const GRID_HEIGHT: i32 = SCREEN_HEIGHT / CELL_SIZE;
const GRID_START_X:i32 = 100;
const GRID_START_Y:i32 = 100;

fn window_conf() -> Conf {
    Conf {
        window_title: String::from("Conway's Game of Life"),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        platform: miniquad::conf::Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn draw_grid(grid: &[Vec<bool>]) {
    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let color = if grid[y as usize][x as usize] {
                Color::from_hex(0xFF00FF)
            } else {
                Color::from_hex(0xCCCCCC)
            };
            draw_rectangle(
                (GRID_START_X + (x * CELL_SIZE)) as f32,
                (GRID_START_Y + (y * CELL_SIZE)) as f32,
                CELL_SIZE as f32,
                CELL_SIZE as f32,
                BLACK,
            );
            draw_rectangle(
                (GRID_START_X + (x * CELL_SIZE)) as f32,
                (GRID_START_Y + (y * CELL_SIZE)) as f32,
                CELL_SIZE as f32 * 0.95,
                CELL_SIZE as f32 * 0.95,
                color,
            );
        }
    }
}

fn tick(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let mut ret_grid = vec![vec![false; GRID_WIDTH as usize]; GRID_HEIGHT as usize];

    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let is_alive = grid[y as usize][x as usize];
            let neighbors = check_neighbor_count(x, y, grid);
            ret_grid[y as usize][x as usize] =
                matches!((is_alive, neighbors), (true, 2) | (true, 3) | (false, 3))
        }
    }
    ret_grid
}

fn check_neighbor_count(x: i32, y: i32, grid: &[Vec<bool>]) -> i32 {
    let directions = [
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, 0),
        (1, -1),
    ];
    let mut alive_cells = 0;
    for dir in directions {
        if is_cell_alive((x + dir.0, y + dir.1), grid) {
            alive_cells += 1;
        }
    }
    alive_cells
}

fn is_cell_alive(tp: (i32, i32), grid: &[Vec<bool>]) -> bool {
    if tp.0 < 0 || tp.0 >= GRID_WIDTH || tp.1 < 0 || tp.1 >= GRID_HEIGHT {
        return false;
    }
    grid[tp.1 as usize][tp.0 as usize]
}
#[macroquad::main(window_conf)]
async fn main() {
    let mut auto_tick = false;

    let tick_rate = 0.1;
    let mut timer = 0.0;

    let mut fps_timer = 0.0;
    let fps_tick_rate = 0.5;

    let mut fps_val = 60;


    let empty_grid = vec![vec![false; GRID_WIDTH as usize]; GRID_HEIGHT as usize];
    let mut current_grid = empty_grid.clone();

    let mut is_holding = false;
    let mut hold_type = true;

    loop {
        let (mouse_x, mouse_y) = mouse_position();

        if is_mouse_button_pressed(MouseButton::Left) {
            is_holding = true;
            let grid_mouse_x = ((mouse_x - GRID_START_X as f32)/ CELL_SIZE as f32).floor()  as i32;
            let grid_mouse_y = ((mouse_y - GRID_START_Y as f32)/ CELL_SIZE as f32).floor()  as i32;
            if (0..GRID_WIDTH).contains(&grid_mouse_x) && (0..GRID_HEIGHT).contains(&grid_mouse_y) {
                hold_type = current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
                current_grid[grid_mouse_y as usize][grid_mouse_x as usize] =
                    !current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
            }
        }
        if is_mouse_button_released(MouseButton::Left) {
            is_holding = false;
        }

        if is_holding {
            let grid_mouse_x = ((mouse_x - GRID_START_X as f32)/ CELL_SIZE as f32).floor()  as i32;
            let grid_mouse_y = ((mouse_y - GRID_START_Y as f32)/ CELL_SIZE as f32).floor() as i32;
            if (0..GRID_WIDTH).contains(&grid_mouse_x)
                && (0..GRID_HEIGHT).contains(&grid_mouse_y)
                && hold_type == current_grid[grid_mouse_y as usize][grid_mouse_x as usize]
            {
                current_grid[grid_mouse_y as usize][grid_mouse_x as usize] =
                    !current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
            }
        }

        if auto_tick {
            timer += get_frame_time();
            while timer >= tick_rate {
                timer -= tick_rate;
                let next_grid = tick(&current_grid);
                current_grid = next_grid;
            }
        }

        if input::is_key_pressed(KeyCode::Escape) {
            break;
        }
        if input::is_key_pressed(KeyCode::Space) {
            let next_grid = tick(&current_grid);
            current_grid = next_grid;
        }
        if input::is_key_pressed(KeyCode::A) {
            auto_tick = !auto_tick;
        }
        if widgets::Button::new("Clear board")
            .position(vec2(25.0, 775.0))
            .size(vec2(150.0, 50.0))
            .ui(&mut root_ui())
        {
            current_grid = empty_grid.clone();
        }
        if widgets::Button::new("Auto tick")
            .position(vec2(200.0, 775.0))
            .size(vec2(150.0, 50.0))
            .ui(&mut root_ui())
        {
            auto_tick = !auto_tick;
        }

        clear_background(Color::from_hex(0x333333));
        draw_grid(&current_grid);
        

        fps_timer += get_frame_time();
        while fps_timer >= fps_tick_rate {
            fps_timer-= fps_tick_rate;
            fps_val = get_fps();
        }
        draw_text(fps_val.to_string(), 700.0, 810.0, 50.0, WHITE);


        next_frame().await;
    }
}
