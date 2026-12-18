use macroquad::{input, prelude::*};
use macroquad::ui::{root_ui, widgets};


const WINDOW_WIDTH:i32 = 800;
const WINDOW_HEIGHT:i32 = 1000;
const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 800;
const CELL_SIZE: i32 = 20;
const GRID_WIDTH: i32 = SCREEN_WIDTH / CELL_SIZE;
const GRID_HEIGHT: i32 = SCREEN_HEIGHT / CELL_SIZE;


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
                (x * CELL_SIZE) as f32,
                (y * CELL_SIZE) as f32,
                CELL_SIZE as f32,
                CELL_SIZE as f32,
                BLACK,
            );
            draw_rectangle(
                (x * CELL_SIZE) as f32,
                (y * CELL_SIZE) as f32,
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


    let mut empty_grid = vec![vec![false; GRID_WIDTH as usize]; GRID_HEIGHT as usize];
    let mut current_grid = empty_grid.clone();
    let trues = vec![
        (5, 5),
        (5, 6),
        (5, 7),
        (4, 7),
        (3, 6),
    ];
    //for (x, y) in trues {
    //   current_grid[y][x] = true;
    //}
    let mut is_holding = false;
    let mut hold_type = true;
    loop {
        let (mouse_x, mouse_y) = mouse_position(); 
        
        if is_mouse_button_pressed(MouseButton::Left) {
            is_holding = true;
            let grid_mouse_x = (mouse_x / CELL_SIZE as f32) as i32;
            let grid_mouse_y = (mouse_y / CELL_SIZE as f32) as i32;
            if grid_mouse_x >= 0 && grid_mouse_x < GRID_WIDTH && grid_mouse_y >= 0 && grid_mouse_y < GRID_HEIGHT {
                hold_type = current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
                current_grid[grid_mouse_y as usize][grid_mouse_x as usize] = !current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
            }
        }
        if is_mouse_button_released(MouseButton::Left){
            is_holding = false;

        }

        if is_holding{
            let grid_mouse_x = (mouse_x / CELL_SIZE as f32) as i32;
            let grid_mouse_y = (mouse_y / CELL_SIZE as f32) as i32;
            if grid_mouse_x >= 0 && grid_mouse_x < GRID_WIDTH && grid_mouse_y >= 0 && grid_mouse_y < GRID_HEIGHT{
                if hold_type == current_grid[grid_mouse_y as usize][grid_mouse_x as usize] {
                    current_grid[grid_mouse_y as usize][grid_mouse_x as usize] = !current_grid[grid_mouse_y as usize][grid_mouse_x as usize];
                }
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
            .position(vec2(25.0, 825.0))
            .size(vec2(150.0, 50.0))
            .ui(&mut *root_ui())
        {
            current_grid = empty_grid.clone();
        }
        if widgets::Button::new("Auto tick")
            .position(vec2(200.0, 825.0))
            .size(vec2(150.0, 50.0))
            .ui(&mut *root_ui())
        {
            auto_tick = !auto_tick;
        }

        clear_background(Color::from_hex(0xFFFFFF));
        draw_grid(&current_grid);
        draw_fps();
        next_frame().await;
    }
}
