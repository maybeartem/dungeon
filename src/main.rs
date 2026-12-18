use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

mod walls;
mod doors;
mod pers;

static LEVEL: AtomicUsize = AtomicUsize::new(1);

const MAP: &[&str] = &[
    "#########################",
    "#.....#.......#.....#####",
    "#.###.#.#####.#.###.#####",
    "#...#...#...#...#...#####",
    "###.#####.#.#####.#######",
    "#...#.....#.....#...#####",
    "#.###.#########.#.#######",
    "#.....#...#.....#...#####",
    "#####.#.#.#.#####.#.#####",
    "#.....#.#.#.....#.#.#####",
    "#.#####.#.#####.#.#.#####",
    "#.#.....#.....#...#.#####",
    "#.#.#########.#####.#####",
    "#...#.....#.....#...#####",
    "###.#.###.#.###.###.#####",
    "#...#...#...#...#...#####",
    "#.#####.#####.#####.#####",
    "#.....#.....#.......D..##",
    "#.###.#####.#####.#######",
    "#...................#####",
    "#########################",
];

// 2-й уровень: 5 комнат по 2 клетки за дверями, проход к волосам и верхним комнатам открыт
const MAP_L2: &[&str] = &[
    "#########################",
    "############.############",
    "############.############",
    "###..D.............D..###",
    "############.############",
    "############.############",
    "########.........########",
    "########.###.###.########",
    "########.###.###.########",
    "########.###.###.########",
    "###..D.............D..###",
    "########.###.###.########",
    "######.#####.###.########",
    "###..............########",
    "###.####.###.###.########",
    "###.####.###.###.########",
    "###.####.###.###.########",
    "###................D..###",
    "###.####.###.############",
    "###..........############",
    "#########################",
];

const DIR_X: [i32; 4] = [0, 1, 0, -1];
const DIR_Y: [i32; 4] = [-1, 0, 1, 0];
const DIR_NAMES: [&str; 4] = ["север", "восток", "юг", "запад"];
const DIR_SYMBOLS: [char; 4] = ['^', '>', 'v', '<'];

const VIEW: [(i32, i32); 13] = [
    (-2, 3), (-1, 3), (0, 3), (1, 3), (2, 3),
    (1, 2), (-1, 2), (0, 2),
    (1, 1), (-1, 1), (0, 1), (1, 0), (-1, 0),
];

const WALL_SPRITE_FOR_VIEW: [usize; 13] = [
    0, 2, 4, 3, 1,
    6, 5, 7,
    9, 8, 10,
    12, 11,
];

const FRAME_W: usize = 26;
const FRAME_H: usize = 14;

// ==== Позиции ====
const KEY_POS: (i32, i32) = (11, 13);
const WELL_POS: (i32, i32) = (22, 17);
const HAIR_POS: (i32, i32) = (12, 1);

// Персонажи 2-го уровня — в 2-клеточных комнатах за дверями
const ROSE_POS: (i32, i32) = (3, 3);
const CINDERELLA_POS: (i32, i32) = (21, 3);
const LILY_POS: (i32, i32) = (3, 10);
const SWAN_POS: (i32, i32) = (21, 10);
const FROG_POS: (i32, i32) = (21, 17);
const BEAR_POS: (i32, i32) = (12, 6);
const THUMB_POS: (i32, i32) = (14, 13);
const WHEEL_POS: (i32, i32) = (3, 19);

const COIN_SPRITE: &str = r#"``````````````````````````
```````````╭────╮``````````
``````````╱     ╲`````````
``````````│  ●  │``````````
```````````╲___╱``````````
``````````````````````````"#;

const BUCKET_SPRITE: &str = r#"`````````╭──────────╮`````
````````╱````````````╲````
```````│``````````````│```
```````│``````````````│```
`````╭────────────────╮````
`````│╲══════════════╱│````
``````╲░░░░░░░░░░░░░░╱`````
```````│░░░░░░░░░░░░│``````
```````│░░░░░░░░░░░░│``````
````````╲░░░░░░░░░░╱```````
````````│░░░░░░░░░░│```````
`````````╲░░░░░░░░╱````````
`````````│░░░░░░░░│````````
`````````╰────────╯````````"#;

const KEY_SPRITE_NEAR: &str = r#"``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
```````╭─╮───┬──╮`````````
```````│`│```│``│`````````
```````╰─╯```╰──╯`````````
``````````````````````````
``````````````````````````"#;

const KEY_SPRITE_MID: &str = r#"``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
````````╭─╮─┬─╮```````````
````````│`│`│`│```````````
````````╰─╯`╰─╯```````````
``````````````````````````
``````````````````````````"#;

const KEY_SPRITE_FAR: &str = r#"``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````````````````````
``````````╭─┬─╮```````````
``````````╰─┴─╯```````````
``````````````````````````
``````````````````````````
``````````````````````````"#;

fn key_sprite_for_dist(dist: i32) -> &'static str {
    if dist >= 3 { KEY_SPRITE_FAR } else if dist == 2 { KEY_SPRITE_MID } else { KEY_SPRITE_NEAR }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item { Key, Bucket, Slipper, Wand }

impl Item {
    fn name(&self) -> &'static str {
        match self {
            Item::Key => "Ключ",
            Item::Bucket => "Ведро",
            Item::Slipper => "Хрустальная туфелька",
            Item::Wand => "Волшебная палочка",
        }
    }
}

fn current_map() -> &'static [&'static str] {
    if LEVEL.load(Ordering::Relaxed) >= 2 { MAP_L2 } else { MAP }
}

fn cell_at(x: i32, y: i32) -> char {
    if x < 0 || y < 0 { return '#'; }
    let (x, y) = (x as usize, y as usize);
    let map = current_map();
    if y >= map.len() || x >= map[y].len() { return '#'; }
    map[y].as_bytes()[x] as char
}

fn is_wall(x: i32, y: i32) -> bool { cell_at(x, y) == '#' }

struct Player {
    x: i32, y: i32, dir: usize,
    inventory: Vec<Item>,
    opened_doors: Vec<(usize, i32, i32)>,
    key_collected: bool,
    wolf_quest_active: bool,
    goats_found: usize,
    gnomes: Vec<(i32, i32)>,
    ground_items: Vec<((i32, i32), Item)>,
    ground_bow: Option<(i32, i32)>,
    holding_bow: bool,
    coins: usize,
    goats: usize,
    rose_done: bool,
    cinderella_done: bool,
    lily_done: bool,
    swan_done: bool,
    frog_done: bool,
    bear_done: bool,
    thumb_done: bool,
    wheel_triggered: bool,
    gnomes_done: Vec<bool>,
}

struct Wolf { x: i32, y: i32 }

impl Wolf {
    fn new() -> Self { Self { x: 14, y: 19 } }

    fn is_passable(&self, x: i32, y: i32, player: &Player) -> bool {
        if x < 0 || y < 0 { return false; }
        let ch = cell_at(x, y);
        if ch == '#' { return false; }
        if ch == 'D' && !player.is_door_open(LEVEL.load(Ordering::Relaxed), x, y) { return false; }
        true
    }

    fn step_towards(&mut self, player: &Player) {
        let map = current_map();
        let w = map[0].len() as i32;
        let h = map.len() as i32;
        let mut dist = vec![vec![-1i32; w as usize]; h as usize];
        let mut q = VecDeque::new();
        dist[player.y as usize][player.x as usize] = 0;
        q.push_back((player.x, player.y));
        while let Some((cx, cy)) = q.pop_front() {
            let d = dist[cy as usize][cx as usize];
            for dir in 0..4 {
                let nx = cx + DIR_X[dir];
                let ny = cy + DIR_Y[dir];
                if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                if dist[ny as usize][nx as usize] != -1 { continue; }
                if !self.is_passable(nx, ny, player) { continue; }
                dist[ny as usize][nx as usize] = d + 1;
                q.push_back((nx, ny));
            }
        }
        let mut best: Option<(i32, i32, i32)> = None;
        for dir in 0..4 {
            let nx = self.x + DIR_X[dir];
            let ny = self.y + DIR_Y[dir];
            if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
            let d = dist[ny as usize][nx as usize];
            if d >= 0 {
                if best.map_or(true, |(_, _, bd)| d < bd) { best = Some((nx, ny, d)); }
            }
        }
        if let Some((nx, ny, _)) = best { self.x = nx; self.y = ny; }
    }

    fn distance_to(&self, player: &Player) -> i32 {
        (self.x - player.x).abs() + (self.y - player.y).abs()
    }
}

#[derive(PartialEq)]
enum MoveOutcome { Moved, BlockedWall, BlockedDoor }

impl Player {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9ABC_DEF0);
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next_rand = || -> usize {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as usize
        };

        // 7 гномов случайно по 1-му этажу
        let mut gnome_cells = Vec::new();
        for (y, row) in MAP.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != '.' { continue; }
                let pos = (x as i32, y as i32);
                if pos == (10, 11) || pos == KEY_POS || pos == WELL_POS { continue; }
                gnome_cells.push(pos);
            }
        }
        for i in (1..gnome_cells.len()).rev() {
            let j = next_rand() % (i + 1);
            gnome_cells.swap(i, j);
        }
        let gnomes: Vec<(i32, i32)> = gnome_cells.into_iter().take(7).collect();

        // 3 предмета на 1-м этаже
        let mut free: Vec<(i32, i32)> = Vec::new();
        for (y, row) in MAP.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != '.' { continue; }
                let pos = (x as i32, y as i32);
                if pos == (10, 11) || pos == KEY_POS || pos == WELL_POS || gnomes.contains(&pos) { continue; }
                free.push(pos);
            }
        }
        for i in (1..free.len()).rev() {
            let j = next_rand() % (i + 1);
            free.swap(i, j);
        }
        let slipper_pos = free.get(0).copied().unwrap_or((2, 2));
        let wand_pos = free.get(1).copied().unwrap_or((3, 2));
        let bow_pos = free.get(2).copied().unwrap_or((4, 2));

        Self {
            x: 10, y: 11, dir: 1,
            inventory: Vec::new(),
            opened_doors: Vec::new(),
            key_collected: false,
            wolf_quest_active: false,
            goats_found: 0,
            gnomes,
            ground_items: vec![(slipper_pos, Item::Slipper), (wand_pos, Item::Wand)],
            ground_bow: Some(bow_pos),
            holding_bow: false,
            coins: 0, goats: 0,
            rose_done: false, cinderella_done: false, lily_done: false,
            swan_done: false, frog_done: false, bear_done: false,
            thumb_done: false, wheel_triggered: false,
            gnomes_done: vec![false; 7],
        }
    }

    fn target_cell(&self, amount: i32) -> (i32, i32) {
        (self.x + DIR_X[self.dir] * amount, self.y + DIR_Y[self.dir] * amount)
    }

    fn forward(&mut self, amount: i32) -> MoveOutcome {
        let (nx, ny) = self.target_cell(amount);
        if is_wall(nx, ny) { return MoveOutcome::BlockedWall; }
        if LEVEL.load(Ordering::Relaxed) >= 2 && (nx, ny) == BEAR_POS && !self.holding_bow && !self.bear_done {
            return MoveOutcome::BlockedWall;
        }
        let lvl = LEVEL.load(Ordering::Relaxed);
        if cell_at(nx, ny) == 'D' && !self.is_door_open(lvl, nx, ny) {
            return MoveOutcome::BlockedDoor;
        }
        self.x = nx; self.y = ny;
        MoveOutcome::Moved
    }

    fn try_unlock_door(&mut self, x: i32, y: i32, enter: bool) -> bool {
        let lvl = LEVEL.load(Ordering::Relaxed);
        if cell_at(x, y) == 'D' && !self.is_door_open(lvl, x, y) && self.has(Item::Key) {
            self.opened_doors.push((lvl, x, y));
            if enter { self.x = x; self.y = y; }
            true
        } else { false }
    }

    fn turn(&mut self, delta: i32) {
        self.dir = (self.dir as i32 + delta).rem_euclid(4) as usize;
    }

    fn has(&self, item: Item) -> bool { self.inventory.contains(&item) }

    fn pickup(&mut self, item: Item) -> bool {
        if self.has(item) { return false; }
        self.inventory.push(item);
        if item == Item::Key { self.key_collected = true; }
        true
    }

    fn is_door_open(&self, lvl: usize, x: i32, y: i32) -> bool {
        self.opened_doors.contains(&(lvl, x, y))
    }
}

fn world_offset(dx: i32, dy: i32, dir: usize) -> (i32, i32) {
    match dir {
        0 => (dx, -dy),
        1 => (dy, dx),
        2 => (-dx, dy),
        3 => (-dy, -dx),
        _ => (0, 0),
    }
}

fn line_of_sight(player: &Player, tx: i32, ty: i32) -> bool {
    let mut x0 = player.x;
    let mut y0 = player.y;
    let x1 = tx;
    let y1 = ty;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let lvl = LEVEL.load(Ordering::Relaxed);
    loop {
        if x0 == x1 && y0 == y1 { return true; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x0 += sx; }
        if e2 <= dx { err += dx; y0 += sy; }
        if x0 == x1 && y0 == y1 { return true; }
        let ch = cell_at(x0, y0);
        if ch == '#' { return false; }
        if ch == 'D' && !player.is_door_open(lvl, x0, y0) { return false; }
    }
}

fn hair_color(_ch: char, _row: usize) -> u8 { 1 }

struct Frame {
    cells: [[char; FRAME_W]; FRAME_H],
    colors: [[u8; FRAME_W]; FRAME_H],
}

impl Frame {
    fn new() -> Self {
        Self { cells: [[' '; FRAME_W]; FRAME_H], colors: [[0; FRAME_W]; FRAME_H] }
    }

    fn overlay(&mut self, sprite: &str) {
        for (y, line) in sprite.lines().enumerate().take(FRAME_H) {
            for (x, ch) in line.chars().enumerate().take(FRAME_W) {
                if ch != '`' { self.cells[y][x] = ch; self.colors[y][x] = 0; }
            }
        }
    }

    fn overlay_at(&mut self, sprite: &str, x_off: usize, y_off: usize) {
        for (y, line) in sprite.lines().enumerate() {
            let fy = y_off + y;
            if fy >= FRAME_H { break; }
            for (x, ch) in line.chars().enumerate() {
                let fx = x_off + x;
                if fx >= FRAME_W { break; }
                if ch != '`' { self.cells[fy][fx] = ch; self.colors[fy][fx] = 0; }
            }
        }
    }

    fn overlay_perspective(&mut self, sprite: &str, dx: i32, dy: i32) {
        let shift_x = match dy { 0 => dx * 8, 1 => dx * 5, 2 => dx * 3, _ => dx * 2 };
        let shift_y = match dy { 0 => 2, 1 => 0, 2 => -1, _ => -2 };
        for (y, line) in sprite.lines().enumerate().take(FRAME_H) {
            for (x, ch) in line.chars().enumerate().take(FRAME_W) {
                if ch == '`' { continue; }
                let fy = y as i32 + shift_y;
                let fx = x as i32 + shift_x;
                if fy >= 0 && fy < FRAME_H as i32 && fx >= 0 && fx < FRAME_W as i32 {
                    self.cells[fy as usize][fx as usize] = ch;
                    self.colors[fy as usize][fx as usize] = 0;
                }
            }
        }
    }

    fn overlay_colored_perspective(&mut self, sprite: &str, color_fn: fn(char, usize) -> u8, dx: i32, dy: i32) {
        let shift_x = match dy { 0 => dx * 8, 1 => dx * 5, 2 => dx * 3, _ => dx * 2 };
        let shift_y = match dy { 0 => 2, 1 => 0, 2 => -1, _ => -2 };
        for (y, line) in sprite.lines().enumerate().take(FRAME_H) {
            for (x, ch) in line.chars().enumerate().take(FRAME_W) {
                if ch == '`' { continue; }
                let fy = y as i32 + shift_y;
                let fx = x as i32 + shift_x;
                if fy >= 0 && fy < FRAME_H as i32 && fx >= 0 && fx < FRAME_W as i32 {
                    self.cells[fy as usize][fx as usize] = ch;
                    self.colors[fy as usize][fx as usize] = color_fn(ch, y);
                }
            }
        }
    }

    fn to_colored_lines(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(FRAME_H);
        for y in 0..FRAME_H {
            let mut s = String::new();
            let mut cur = 0u8;
            for x in 0..FRAME_W {
                let c = self.cells[y][x];
                let col = self.colors[y][x];
                if col != cur {
                    s.push_str("\x1b[0m");
                    match col {
                        1 => s.push_str("\x1b[1;33m"),
                        2 => s.push_str("\x1b[38;5;214m"),
                        3 => s.push_str("\x1b[1;35m"),
                        4 => s.push_str("\x1b[1;32m"),
                        5 => s.push_str("\x1b[1;93m"),
                        _ => {}
                    }
                    cur = col;
                }
                s.push(c);
            }
            if cur != 0 { s.push_str("\x1b[0m"); }
            out.push(s);
        }
        out
    }
}

fn visible_blocks(player: &Player) -> Vec<(i32, i32, char)> {
    VIEW.iter().map(|&(dx, dy)| {
        let (ox, oy) = world_offset(dx, dy, player.dir);
        let (x, y) = (player.x + ox, player.y + oy);
        (x, y, cell_at(x, y))
    }).collect()
}

fn print_visible_blocks(player: &Player) {
    println!("\nВидимые блоки (по позициям обзора):");
    for (i, (x, y, ch)) in visible_blocks(player).iter().enumerate() {
        let kind = match *ch { '#' => "стена", 'D' => "дверь", _ => "проход" };
        println!("  [{:2}] ({:3}, {:3}) — {} '{}'", i, x, y, kind, ch);
    }
}

fn pad_to(s: &str, width: usize) -> String {
    let count = s.chars().count();
    if count >= width { s.chars().take(width).collect() }
    else {
        let mut out = String::with_capacity(width);
        out.push_str(s);
        out.push_str(&" ".repeat(width - count));
        out
    }
}

fn top_border(title: &str, inner: usize) -> String {
    let total = inner + 2;
    let t = format!(" {} ", title);
    let tlen = t.chars().count();
    let left = 1usize;
    if tlen + left >= total { return format!("╔{}╗", t.chars().take(total).collect::<String>()); }
    let right = total - tlen - left;
    format!("╔{}{}{}╗", "═".repeat(left), t, "═".repeat(right))
}

fn bottom_border(inner: usize) -> String { format!("╚{}╝", "═".repeat(inner + 2)) }
fn mid_border(inner: usize) -> String { format!("╠{}╣", "═".repeat(inner + 2)) }
fn panel_line(text: &str, inner: usize) -> String { format!("║ {} ║", pad_to(text, inner)) }

fn condition_panel(player: &Player, wolf: &Wolf) -> Vec<String> {
    let inner: usize = 50;
    let y = "\x1b[1;33m"; let g = "\x1b[1;32m"; let w = "\x1b[1;37m";
    let c = "\x1b[1;36m"; let red = "\x1b[1;31m"; let r = "\x1b[0m";
    let key_ok = player.key_collected;
    let lvl = LEVEL.load(Ordering::Relaxed);
    let door_ok = player.is_door_open(1, 20, 17);
    let d = wolf.distance_to(player);
    let mut lines = Vec::with_capacity(FRAME_H);
    lines.push(format!("{}{}{}", y, top_border("УСЛОВИЯ / УКАЗАНИЯ", inner), r));
    if lvl >= 2 {
        lines.push(format!("{}{}{}", g, panel_line("Вы на 2-м уровне: дно колодца", inner), r));
        lines.push(format!("{}{}{}", w, panel_line("5 комнат за дверями (общий ключ)", inner), r));
    } else if player.wolf_quest_active {
        lines.push(format!("{}{}{}", g, panel_line("Волк: вы договорились, он больше не нападает", inner), r));
        lines.push(format!("{}{}{}", w, panel_line("Задание Волка: помочь найти козлят", inner), r));
    } else {
        lines.push(format!("{}{}{}", red, panel_line(&format!("! Волк преследует! Дист: {}", d), inner), r));
        lines.push(format!("{}{}{}", w, panel_line("Если догонит — выбор: говорить или убежать", inner), r));
    }
    lines.push(format!("{}{}{}", y, mid_border(inner), r));
    let key_text = if key_ok { "[V] Найти ключ на (11,13)" } else { "[ ] Найти ключ на (11,13)" };
    lines.push(format!("{}{}{}", if key_ok { g } else { w }, panel_line(key_text, inner), r));
    let door_text = if door_ok { "[V] Открыть дверь (20,17)" } else { "[ ] Открыть дверь (20,17)" };
    lines.push(format!("{}{}{}", if door_ok { g } else { w }, panel_line(door_text, inner), r));
    if player.wolf_quest_active {
        let descended = lvl >= 2;
        let desc_text = if descended { "[V] Спуститься в глубь колодца" } else { "[ ] Спуститься в глубь колодца" };
        lines.push(format!("{}{}{}", if descended { g } else { w }, panel_line(desc_text, inner), r));
        let done = player.goats_found >= 7;
        let goats_text = format!("{} Найти семеро козлят, похищенных гномами {}/7",
            if done { "[V]" } else { "[ ]" }, player.goats_found);
        lines.push(format!("{}{}{}", if done { g } else { w }, panel_line(&goats_text, inner), r));
    } else {
        lines.push(format!("{}{}{}", c, panel_line("• Разговор с Волком откроет новое задание", inner), r));
    }
    if lvl >= 2 {
        let coin_text = format!("Монеты для гномов: {}/7", player.coins);
        lines.push(format!("{}{}{}", if player.coins >= 7 { g } else { w }, panel_line(&coin_text, inner), r));
        let goat_text = format!("Козлята у вас: {}/7", player.goats);
        lines.push(format!("{}{}{}", if player.goats >= 7 { g } else { w }, panel_line(&goat_text, inner), r));
    }
    lines.push(format!("{}{}{}", y, bottom_border(inner), r));
    lines
}

fn render_view(player: &Player, wolf: &Wolf) {
    let mut frame = Frame::new();
    let mut order: Vec<usize> = (0..VIEW.len()).collect();
    order.sort_by_key(|&i| -(VIEW[i].0.abs() + VIEW[i].1.abs()));
    let lvl = LEVEL.load(Ordering::Relaxed);

    // Игрок считается вошедшим в комнату, только когда стоит в её 2 клетках
    let in_rose_room = player.y == 3 && player.x <= 4;
    let in_cind_room = player.y == 3 && player.x >= 20;
    let in_lily_room = player.y == 10 && player.x <= 4;
    let in_swan_room = player.y == 10 && player.x >= 20;
    let in_frog_room = player.y == 17 && player.x >= 20;

    for i in order {
        let (dx, dy) = VIEW[i];
        let (ox, oy) = world_offset(dx, dy, player.dir);
        let (x, y) = (player.x + ox, player.y + oy);
        let cell = cell_at(x, y);
        let block = WALL_SPRITE_FOR_VIEW[i];

        match cell {
            '#' => frame.overlay(walls::get_scene(block)),
            'D' => {
                if line_of_sight(player, x, y) {
                    let sprite_dir = if dx == 0 { 0 } else if dx > 0 { 1 } else { 3 };
                    frame.overlay(doors::get_door(block, sprite_dir));
                }
            }
            _ => {}
        }

        if lvl == 1 {
            if !player.key_collected && (x, y) == KEY_POS && cell == '.' && line_of_sight(player, x, y) {
                let dist = dx.abs() + dy;
                frame.overlay_perspective(key_sprite_for_dist(dist), dx, dy);
            }
            if (x, y) == (wolf.x, wolf.y) && line_of_sight(player, x, y) {
                let dist = dx.abs() + dy;
                frame.overlay_perspective(pers::get_wolf(dist), dx, dy);
            }
            if (x, y) == WELL_POS && line_of_sight(player, x, y) {
                frame.overlay_perspective(pers::WELL, dx, dy);
            }
            for (i, &(gx, gy)) in player.gnomes.iter().enumerate() {
                if (x, y) == (gx, gy) && !player.gnomes_done[i] && line_of_sight(player, x, y) {
                    let dist = dx.abs() + dy;
                    frame.overlay_perspective(pers::get_gnome(dist), dx, dy);
                }
            }
            for &((ix, iy), item) in &player.ground_items {
                if (x, y) == (ix, iy) && line_of_sight(player, x, y) {
                    let dist = dx.abs() + dy;
                    match item {
                        Item::Slipper => frame.overlay_perspective(pers::get_slipper(dist), dx, dy),
                        Item::Wand => frame.overlay_perspective(pers::get_wand(dist), dx, dy),
                        _ => {}
                    }
                }
            }
            if let Some((bx, by)) = player.ground_bow {
                if (x, y) == (bx, by) && line_of_sight(player, x, y) {
                    let dist = dx.abs() + dy;
                    frame.overlay_perspective(pers::get_bow(dist), dx, dy);
                }
            }
        } else {
            if (x, y) == HAIR_POS && line_of_sight(player, x, y) {
                let dist = dx.abs() + dy;
                frame.overlay_colored_perspective(pers::get_rapunzel_hair(dist), hair_color, dx, dy);
            }
            if line_of_sight(player, x, y) {
                let dist = dx.abs() + dy;
                if (x, y) == ROSE_POS && !player.rose_done && in_rose_room {
                    frame.overlay_perspective(pers::get_rose(dist), dx, dy);
                }
                if (x, y) == CINDERELLA_POS && !player.cinderella_done && in_cind_room {
                    frame.overlay_perspective(pers::get_cinderella(dist), dx, dy);
                }
                if (x, y) == LILY_POS && !player.lily_done && in_lily_room {
                    frame.overlay_perspective(pers::get_lily(dist), dx, dy);
                }
                if (x, y) == SWAN_POS && !player.swan_done && in_swan_room {
                    frame.overlay_perspective(pers::get_swan(dist), dx, dy);
                }
                if (x, y) == FROG_POS && !player.frog_done && in_frog_room {
                    frame.overlay_perspective(pers::get_frog(dist), dx, dy);
                }
                if (x, y) == BEAR_POS && !player.bear_done {
                    frame.overlay_perspective(pers::get_bear(dist), dx, dy);
                }
                if (x, y) == THUMB_POS && !player.thumb_done {
                    frame.overlay_perspective(pers::get_thumbelina(dist), dx, dy);
                }
                if (x, y) == WHEEL_POS {
                    frame.overlay_perspective(pers::get_spinning_wheel(dist), dx, dy);
                }
            }
        }
    }

    if player.holding_bow {
        frame.overlay_at(pers::BOW_HELD, 17, 9);
    }

    println!("\nВид от первого лица:");
    let frame_lines = frame.to_colored_lines();
    let panel = condition_panel(player, wolf);
    for i in 0..FRAME_H {
        let f = frame_lines.get(i).map(|s| s.as_str()).unwrap_or("");
        let p = panel.get(i).map(|s| s.as_str()).unwrap_or("");
        println!("{}   {}", f, p);
    }
}

fn print_map(player: &Player, wolf: &Wolf) {
    let lvl = LEVEL.load(Ordering::Relaxed);
    println!("\nКарта подземелья (уровень {}):", lvl);
    for (y, row) in current_map().iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let pos = (x as i32, y as i32);
            if x as i32 == player.x && y as i32 == player.y {
                print!("{}", DIR_SYMBOLS[player.dir]);
            } else if lvl == 1 && pos == (wolf.x, wolf.y) {
                print!("W");
            } else if lvl == 1 && !player.key_collected && pos == KEY_POS {
                print!("К");
            } else if lvl == 1 && pos == WELL_POS {
                print!("О");
            } else if lvl == 1 && player.gnomes.iter().enumerate().any(|(i, p)| *p == pos && !player.gnomes_done[i]) {
                print!("Г");
            } else if lvl == 1 && player.ground_items.iter().any(|&(p, _)| p == pos) {
                let item = player.ground_items.iter().find(|&&(p, _)| p == pos).unwrap().1;
                match item { Item::Slipper => print!("Т"), Item::Wand => print!("П"), _ => print!("?") }
            } else if lvl == 1 && player.ground_bow == Some(pos) {
                print!("Л");
            } else if lvl >= 2 && pos == HAIR_POS {
                print!("В");
            } else if lvl >= 2 && !player.rose_done && pos == ROSE_POS { print!("Р");
            } else if lvl >= 2 && !player.cinderella_done && pos == CINDERELLA_POS { print!("З");
            } else if lvl >= 2 && !player.lily_done && pos == LILY_POS { print!("Л");
            } else if lvl >= 2 && !player.swan_done && pos == SWAN_POS { print!("Б");
            } else if lvl >= 2 && !player.frog_done && pos == FROG_POS { print!("Я");
            } else if lvl >= 2 && !player.bear_done && pos == BEAR_POS { print!("М");
            } else if lvl >= 2 && !player.thumb_done && pos == THUMB_POS { print!("Д");
            } else if lvl >= 2 && pos == WHEEL_POS { print!("П");
            } else if ch == 'D' && player.is_door_open(lvl, x as i32, y as i32) { print!("+");
            } else { print!("{}", ch); }
        }
        println!();
    }
    if lvl == 1 {
        println!("Обозначения: ^v<> игрок | W волк | К ключ | О колодец | Г гномы | Т туфелька | П палочка | Л лук | D дверь");
    } else {
        println!("Обозначения: ^v<> игрок | В волосы | Р Розочка | З Золушка | Л Лилия | Б Лебедь | Я Лягушка | М Медведь | Д Дюймовочка | П прялка | D дверь | + открытая");
        println!("Волосы Рапунцель (В): x = {}, y = {}", HAIR_POS.0, HAIR_POS.1);
    }
}

fn print_inventory(player: &Player) {
    let inner: usize = 46;
    println!("\x1b[1;33m╔{}╗\x1b[0m", "═".repeat(inner));
    println!("\x1b[1;33m║\x1b[0m {:<inner$} \x1b[1;33m║\x1b[0m", "ИНВЕНТАРЬ:", inner = inner - 2);
    if player.inventory.is_empty() {
        println!("\x1b[1;33m║\x1b[0m {:<inner$} \x1b[1;33m║\x1b[0m", "  (пусто)", inner = inner - 2);
    } else {
        for (i, item) in player.inventory.iter().enumerate() {
            let line = format!("  {}. [★] {}", i + 1, item.name());
            println!("\x1b[1;33m║\x1b[0m \x1b[1;32m{:<inner$}\x1b[0m \x1b[1;33m║\x1b[0m", line, inner = inner - 2);
        }
    }
    println!("\x1b[1;33m╚{}╝\x1b[0m", "═".repeat(inner));
    if player.holding_bow { println!("\x1b[1;36m  [в руках] Лук со стрелой\x1b[0m"); }
    println!("  Золотые монеты: {} | Козлята: {}", player.coins, player.goats);
}

fn wrap_text(text: &str, max_w: usize) -> Vec<String> {
    if text.is_empty() { return vec![String::new()]; }
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() { out.push(String::new()); continue; }
        let mut cur = String::new();
        for word in paragraph.split_whitespace() {
            let wlen = word.chars().count();
            if wlen > max_w {
                if !cur.is_empty() { out.push(cur); cur = String::new(); }
                let chars: Vec<char> = word.chars().collect();
                for chunk in chars.chunks(max_w) { out.push(chunk.iter().collect()); }
            } else if cur.is_empty() {
                cur.push_str(word);
            } else if cur.chars().count() + 1 + wlen <= max_w {
                cur.push(' ');
                cur.push_str(word);
            } else {
                out.push(cur);
                cur = word.to_string();
            }
        }
        if !cur.is_empty() { out.push(cur); }
    }
    out
}

fn print_boxed_lines(lines: &[&str]) {
    let inner: usize = 60;
    println!("╔{}╗", "═".repeat(inner));
    println!("║{}║", " ".repeat(inner));
    for raw in lines {
        for w in wrap_text(raw, inner - 2) {
            let len = w.chars().count();
            let left = (inner - len) / 2;
            let right = inner - len - left;
            println!("║{}{}{}║", " ".repeat(left), w, " ".repeat(right));
        }
    }
    println!("║{}║", " ".repeat(inner));
    println!("╚{}╝", "═".repeat(inner));
}

fn show_fullscreen_key_message() {
    print!("\x1b[2J\x1b[1;1H");
    print_boxed_lines(&["***  ВЫ ПОДОБРАЛИ КЛЮЧ!  ***"]);
    thread::sleep(Duration::from_millis(1500));
    print!("\x1b[2J\x1b[1;1H");
}

fn show_fullscreen_bucket_message() {
    print!("\x1b[2J\x1b[1;1H");
    for line in BUCKET_SPRITE.lines() { println!("{}", line.replace('`', " ")); }
    println!();
    print_boxed_lines(&["***  У ВАС ЕСТЬ ВЕДРО!  ***"]);
    thread::sleep(Duration::from_millis(1800));
    print!("\x1b[2J\x1b[1;1H");
}

fn show_fullscreen_item_message(sprite: &str, msg: &str) {
    print!("\x1b[2J\x1b[1;1H");
    for line in sprite.lines() { println!("{}", line.replace('`', " ")); }
    println!();
    print_boxed_lines(&[msg]);
    thread::sleep(Duration::from_millis(1800));
    print!("\x1b[2J\x1b[1;1H");
}

fn handle_wolf_catch(player: &mut Player) -> bool {
    print!("\x1b[2J\x1b[1;1H");
    print_boxed_lines(&[
        "ВОЛК ВАС НАСТИГ!",
        "Что вы сделаете?",
        "1 / talk — Поговорить с Волком",
        "2 / run  — Убежать",
    ]);
    print!("Ваш выбор > ");
    let _ = io::stdout().flush();
    let mut ans = String::new();
    if io::stdin().read_line(&mut ans).is_err() { return false; }
    let a = ans.trim().to_ascii_lowercase();
    if a == "1" || a == "talk" || a == "поговорить" {
        player.wolf_quest_active = true;
        print!("\x1b[2J\x1b[1;1H");
        print_boxed_lines(&[
            "РАЗГОВОР С ВОЛКОМ-ОБОРОТНЕМ",
            "Волк говорит:",
            "\"Я не буду тебя есть, если ты мне поможешь найти семеро козлят\"",
            "Волк даёт вам ведро для спуска в колодец.",
        ]);
        thread::sleep(Duration::from_millis(2000));
        player.pickup(Item::Bucket);
        show_fullscreen_bucket_message();
        true
    } else {
        print!("\x1b[2J\x1b[1;1H");
        print_boxed_lines(&[
            "ВЫ ПОПЫТАЛИСЬ УБЕЖАТЬ...",
            "Волк мгновенно настиг вас и растерзал!",
            "ИГРА ОКОНЧЕНА.",
        ]);
        thread::sleep(Duration::from_millis(2000));
        false
    }
}

fn ask_yes_no(question: &str) -> bool {
    print!("{} (yes/no) > ", question);
    let _ = io::stdout().flush();
    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() { return false; }
    matches!(answer.trim().to_lowercase().as_str(), "yes" | "y")
}

fn award_coin(player: &mut Player, message: &str) {
    player.coins += 1;
    show_fullscreen_item_message(COIN_SPRITE, &format!("Вы добыли монету! {} ({}/7)", message, player.coins));
}

fn handle_interactions(player: &mut Player) -> bool {
    let pos = (player.x, player.y);
    let lvl = LEVEL.load(Ordering::Relaxed);
    if lvl == 1 {
        for i in 0..player.gnomes.len() {
            if player.gnomes[i] == pos && !player.gnomes_done[i] {
                if player.coins > 0 {
                    if ask_yes_no("Отдать гному одну золотую монету за козлёнка?") {
                        player.coins -= 1;
                        player.goats += 1;
                        player.goats_found = player.goats;
                        player.gnomes_done[i] = true;
                        println!("Гномы готовы на всё ради золота.");
                        show_fullscreen_item_message(pers::GOAT, "Вы получили козлёнка!");
                    }
                } else {
                    println!("Гном: Принеси золотую монету — получишь козлёнка.");
                }
                break;
            }
        }
        return false;
    }

    if pos == ROSE_POS && !player.rose_done {
        println!("Розочка спрашивает: «Я красивая?»");
        if ask_yes_no("Ответить, что она красивая?") {
            println!("Вы будете заботиться обо мне.");
            player.rose_done = true;
            award_coin(player, "Розочка подарила золотую монету.");
        } else {
            print!("\x1b[2J\x1b[1;1H");
            print_boxed_lines(&["Шипы Розочки настигли вас.", "Игра окончена!"]);
            thread::sleep(Duration::from_millis(1500));
            return true;
        }
    } else if pos == CINDERELLA_POS && !player.cinderella_done {
        if player.has(Item::Slipper) {
            println!("Золушка: Это моя туфелька! Спасибо, что нашли её.");
            player.inventory.retain(|&i| i != Item::Slipper);
            player.cinderella_done = true;
            award_coin(player, "Золушка вручила вам монету.");
        } else {
            println!("Золушка: Помогите найти мою хрустальную туфельку.");
        }
    } else if pos == LILY_POS && !player.lily_done {
        println!("Лилия просит спеть песню. Вставьте пропущенные слова:");
        println!("Солнца яркий ___,\nПуть найди во ___!\nЯ прошу - ___,\nЧто так желанно мне!");
        let blanks = [("Солнца яркий ___,", "луч"), ("Путь найди во ___!", "мгле"), ("Я прошу - ___,", "верни")];
        let mut correct = true;
        for (line, word) in blanks {
            print!("{} ", line);
            let _ = io::stdout().flush();
            let mut answer = String::new();
            if io::stdin().read_line(&mut answer).is_err() { correct = false; break; }
            if answer.trim().eq_ignore_ascii_case(word) { println!("Верно!"); }
            else { println!("Не совсем. Правильное слово: {}", word); correct = false; }
        }
        if correct {
            player.lily_done = true;
            award_coin(player, "Лилия наградила вас за песню.");
        } else {
            println!("Лилия: Попробуйте спеть ещё раз, когда будете готовы.");
        }
    } else if pos == SWAN_POS && !player.swan_done {
        if player.has(Item::Wand) {
            if ask_yes_no("Расколдовать лебедя волшебной палочкой?") {
                println!("Лебедь: Спасибо!");
                player.swan_done = true;
                println!("Лебедь испарился.");
                award_coin(player, "Лебедь оставил вам монету.");
            } else if ask_yes_no("Застрелить лебедя из лука?") && player.holding_bow {
                player.swan_done = true;
                award_coin(player, "Вы получили монету.");
            }
        } else if player.holding_bow {
            if ask_yes_no("Застрелить лебедя из лука?") {
                player.swan_done = true;
                award_coin(player, "Вы получили монету.");
            } else { println!("Лебедь продолжает ждать."); }
        } else {
            println!("Лебедь заколдован. Нужна волшебная палочка или лук.");
        }
    } else if pos == FROG_POS && !player.frog_done {
        if ask_yes_no("Поцеловать лягушку?") {
            player.frog_done = true;
            award_coin(player, "Вы поцеловали лягушку. Это было очень противно, но зато получили монету.");
        } else {
            println!("Фу, я не из таких...");
        }
    } else if pos == BEAR_POS && !player.bear_done {
        if player.holding_bow {
            println!("Вы выстрелили из лука и победили медведя!");
            player.bear_done = true;
            award_coin(player, "Монета за побеждённого медведя.");
        } else {
            println!("Медведь преграждает коридор. Нужен лук!");
        }
    } else if pos == THUMB_POS && !player.thumb_done {
        player.thumb_done = true;
        award_coin(player, "Ох нет, ох чёрт... кажется на моём ботинке дерьмо, а нет это Дюймовочка...");
    }

    let dist_to_wheel = (player.x - WHEEL_POS.0).abs() + (player.y - WHEEL_POS.1).abs();
    if !player.wheel_triggered
        && dist_to_wheel <= 2
        && line_of_sight(player, WHEEL_POS.0, WHEEL_POS.1)
    {
        player.wheel_triggered = true;
        print!("\x1b[2J\x1b[1;1H");
        print_boxed_lines(&["zzz", "Вы увидели прялку, заснули.", "Игра окончена."]);
        thread::sleep(Duration::from_secs(2));
        return true;
    }
    false
}

fn draw_status(player: &mut Player, wolf: &Wolf) {
    if LEVEL.load(Ordering::Relaxed) == 1 {
        if !player.key_collected && (player.x, player.y) == KEY_POS {
            if player.pickup(Item::Key) { show_fullscreen_key_message(); }
        }
        if let Some(idx) = player.ground_items.iter().position(|&((ix, iy), _)| (ix, iy) == (player.x, player.y)) {
            let (_, item) = player.ground_items.remove(idx);
            match item {
                Item::Slipper => {
                    player.inventory.push(Item::Slipper);
                    show_fullscreen_item_message(pers::SLIPPER_NEAR, "***  ВЫ ПОДОБРАЛИ ХРУСТАЛЬНУЮ ТУФЕЛЬКУ!  ***");
                }
                Item::Wand => {
                    player.inventory.push(Item::Wand);
                    show_fullscreen_item_message(pers::WAND_NEAR, "***  ВЫ ПОДОБРАЛИ ВОЛШЕБНУЮ ПАЛОЧКУ!  ***");
                }
                _ => {}
            }
        }
        if player.ground_bow == Some((player.x, player.y)) {
            player.ground_bow = None;
            player.holding_bow = true;
            show_fullscreen_item_message(pers::BOW_NEAR, "***  ВЫ ВЗЯЛИ ЛУК СО СТРЕЛОЙ В РУКИ!  ***");
        }
    }
    print_inventory(player);
    println!("\nx = {}, y = {}, уровень: {}, направление: {}",
        player.x, player.y, LEVEL.load(Ordering::Relaxed), DIR_NAMES[player.dir]);
    print_visible_blocks(player);
    render_view(player, wolf);
}

fn main() {
    let mut player = Player::new();
    let mut wolf = Wolf::new();
    let mut input = String::new();
    println!("ПОДЗЕМЕЛЬЕ");
    println!("W/S — шаг вперёд/назад | A/D — поворот | map — карта | i — инвентарь | Q — выход");
    println!("Осторожно: по коридорам бродит Волк-оборотень!");
    draw_status(&mut player, &wolf);

    loop {
        print!("\nКоманда > ");
        if io::stdout().flush().is_err() { break; }
        input.clear();
        if io::stdin().read_line(&mut input).is_err() { break; }
        let mut player_acted = false;

        match input.trim().to_ascii_lowercase().as_str() {
            "w" | "s" => {
                let step = if input.trim().to_ascii_lowercase() == "w" { 1 } else { -1 };
                let (nx, ny) = player.target_cell(step);
                match player.forward(step) {
                    MoveOutcome::BlockedWall => {
                        if step > 0 { println!("Впереди стена!"); } else { println!("Сзади стена!"); }
                    }
                    MoveOutcome::BlockedDoor => {
                        if player.has(Item::Key) {
                            if ask_yes_no("Дверь заперта. Открыть её ключом?") {
                                if player.try_unlock_door(nx, ny, false) {
                                    println!("🔑 Дверь открыта! Теперь можно пройти внутрь (W).");
                                }
                            } else { println!("Вы не стали открывать дверь."); }
                        } else { println!("Дверь заперта! Нужен ключ."); }
                    }
                    MoveOutcome::Moved => { player_acted = true; }
                }
            }
            "a" => { player.turn(-1); player_acted = true; }
            "d" => { player.turn(1); player_acted = true; }
            "map" | "m" => print_map(&player, &wolf),
            "i" | "inv" | "inventory" => { print_inventory(&player); continue; }
            "q" | "exit" => break,
            "" => continue,
            _ => { println!("Неизвестная команда. Используй W, S, A, D, map, i или Q."); continue; }
        }

        if player_acted {
            if LEVEL.load(Ordering::Relaxed) == 1
                && (player.x, player.y) == WELL_POS
                && player.has(Item::Bucket)
            {
                if ask_yes_no("Использовать ведро на колодце?") {
                    LEVEL.store(2, Ordering::Relaxed);
                    player.x = 12; player.y = 19; player.dir = 0;
                    print!("\x1b[2J\x1b[1;1H");
                    println!("Вы спустились в глубь колодца!");
                    thread::sleep(Duration::from_millis(1500));
                } else {
                    println!("Вы решили пока не спускаться.");
                }
            }

            if handle_interactions(&mut player) { break; }

            if LEVEL.load(Ordering::Relaxed) >= 2 && (player.x, player.y) == HAIR_POS {
                if ask_yes_no("Подняться по волосам Рапунцель наверх?") {
                    LEVEL.store(1, Ordering::Relaxed);
                    player.x = 2; player.y = 1; player.dir = 2;
                    print!("\x1b[2J\x1b[1;1H");
                    println!("Вы поднялись по волосам Рапунцель на 1-й уровень!");
                    thread::sleep(Duration::from_millis(1500));
                } else {
                    println!("Вы остались внизу.");
                }
            }

            if LEVEL.load(Ordering::Relaxed) == 1
                && player.wolf_quest_active
                && player.goats >= 7
                && wolf.distance_to(&player) <= 1
            {
                print!("\x1b[2J\x1b[1;1H");
                print_boxed_lines(&[
                    "Вы справились!",
                    "Волк вывел вас из подземелья...",
                ]);
                break;
            }

            if LEVEL.load(Ordering::Relaxed) == 1 && !player.wolf_quest_active {
                wolf.step_towards(&player);
                if wolf.distance_to(&player) <= 1 {
                    if !handle_wolf_catch(&mut player) { break; }
                }
            }
        }

        draw_status(&mut player, &wolf);
    }
    println!("Исследование завершено.");
}
