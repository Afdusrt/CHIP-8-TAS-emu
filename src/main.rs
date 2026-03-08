use raylib::prelude::*;
mod chip8; // chip8 emulator mockup

fn draw_screen(pane: Pane, chip8: &chip8::Chip8, d: &mut RaylibDrawHandle) {
	let x = pane.x;
	let y = pane.y;
	let w = pane.w;
	
	let pixel_size = (w as f32-63.0) / 64.0;
    for row in 0..32 {
        for col in 0..64 {
            if chip8.display_array[row * 64 + col] { // white pixel
                d.draw_rectangle_rec(Rectangle::new(
					col as f32 * (pixel_size+1.0) + x,
                    row as f32 * (pixel_size+1.0) + y,
                    pixel_size,
                    pixel_size,
                ), Color::WHITE,);
            }
        }
    }
}

fn draw_keypad(pane: Pane, chip8: &mut chip8::Chip8, d: &mut RaylibDrawHandle) {
	let keys = ["1","2","3","C",
				"4","5","6","D",
				"7","8","9","E",
				"A","0","B","F"];
let layout = [
    0x1, 0x2, 0x3, 0xC,
    0x4, 0x5, 0x6, 0xD,
    0x7, 0x8, 0x9, 0xE,
    0xA, 0x0, 0xB, 0xF
];

	let x = pane.x;
	let y = pane.y;
	let w = pane.w;
	let h = pane.h;
	
	let key_width = (w -3.0) / 4.0;
	let key_height = (h -3.0) / 4.0;
	
	for row in 0..4 {
		for col in 0..4 {
			/*
			if d.gui_toggle(Rectangle::new(
				col as f32 * (key_width+1.0) +x,
				row as f32 * (key_height+1.0) +y,
				key_width,
				key_height
			), &keys[row * 4 + col], &mut chip8.keypad[row * 4 + col]) {
				//nothing. no need
			}
			*/
			/*d.gui_toggle(Rectangle::new(
				col as f32 * (key_width+1.0) +x,
				row as f32 * (key_height+1.0) +y,
				key_width,
				key_height
			), &keys[row * 4 + col], &mut chip8.keypad[row * 4 + col]);
			*/
			
			let i = row * 4 + col;
let key_index = layout[i] as usize;

d.gui_toggle(
    Rectangle::new(
        col as f32 * (key_width+1.0) + x,
        row as f32 * (key_height+1.0) + y,
        key_width,
        key_height
    ),
    keys[i],
    &mut chip8.keypad[key_index]
);

		}
	}
}

fn draw_emu_buttons(pane: Pane, chip8: &mut chip8::Chip8, d: &mut RaylibDrawHandle) {
	let buttons = ["Load Rom","Save State WIP","Load State WIP"];
	
	let x = pane.x;
	let y = pane.y;
	let w = pane.w;
	let h = pane.h;
	
	let button_width = (w -((buttons.len()-1) as f32)) / (buttons.len() as f32);
	
	for col in 0..buttons.len() {
		if d.gui_button(Rectangle::new(
			col as f32 * (button_width+1.0) +x,
			0 as f32 * (button_width+1.0) +y,
			button_width,
			h
		), &buttons[col]) {
			match buttons[col] {
				"Load Rom" => { println!("load rom button pressed"); },
				_ => { eprintln!("oh wow button doesnt exist"); }
			}	
		}
	}
}

fn draw_compass(pane: Pane, chip8: &mut chip8::Chip8, d: &mut RaylibDrawHandle, to_be_frame_step: &mut i32) {
	//layout
	//
	//[pc indicator][frame step]
	//[compass                 ]
	
	//frame step (50% of left, 50% of bottom)
	let x = pane.w / 2.0;
	let button_width = pane.w / 2.0 / 5.0;
	//let button_height = pane.h / 2.0 / 2.0;
	let button_height = pane.h / 2.0 / 2.0;
	
	//previous input opcode
	if d.gui_button(
		Rectangle::new( 0.0, pane.y, pane.w / 4.0, button_height *2.0),
			&format!("STEP UNTIL INPUT"),
    ) {
		chip8.step_until_input();
    }
	
	//next input opcode
	if d.gui_button(
		Rectangle::new( pane.w / 4.0, pane.y, pane.w / 4.0, button_height *2.0),
			&format!("STEP BY 1"),
    ) {
		chip8.instructions_step();
    }
	
	/*
	for i in 0..4 {
		let mut step: u16 = 1;
        for _n in 0..i {
            step *= 10;
        }
        
        //row 1
        if d.gui_button(
			Rectangle::new( (i as f32)*button_width +x, pane.y, button_width, button_height),
			&format!("+{}", step),
        ) {
            *to_be_frame_step += step as i32;
            //chip8.program_counter += step * 2;
        }
        
        //row 2
        if d.gui_button(
			Rectangle::new( (i as f32)*button_width +x, pane.y+button_height, button_width, button_height),
			&format!("-{} WIP", step),
        ) {
            *to_be_frame_step -= step as i32;
            //chip8.program_counter -= step * 2;
        }
	}
	*/
	//pause button
	d.gui_toggle(Rectangle::new(
		4.0*button_width +x,
		pane.y,
		button_width,
		button_height
	), "paused", &mut chip8.is_paused);
	
	//======================================
	//======================================
	
	//how much opcodes to see per row
	let rows_count: i32 = 2;
	let seek_count: i32 = 10;
	let opcode_width = pane.w / seek_count as f32;
	let opcode_height = (pane.h / 2.0) / (rows_count as f32);
	
	for row in 0..rows_count {
		for seek in 0..seek_count {
			
			//let index = (row * seek_count + seek + chip8.program_counter as i32) as usize * 2;
			
			let instruction_offset = (row * seek_count + seek) * 2;
			let index = chip8.program_counter as usize + instruction_offset as usize;

			let high = chip8.memory_array[index] as u16;
			let low  = chip8.memory_array[index + 1] as u16;

			let opcode = (high << 8) | low;

			d.gui_label(
            Rectangle::new(
                seek as f32 * opcode_width,
                (pane.y + (pane.h / 2.0)) + (row as f32 * opcode_height),
                opcode_width,
                opcode_height,
				), &format!("{:X}", opcode),
			);
			
		}
	}
}

fn draw_info(pane: Pane, chip8: &mut chip8::Chip8, d: &mut RaylibDrawHandle) {
	//so get how many info things and that will like do the thing ig haha
	
}

struct Pane {
	x: f32,
	y: f32,
	w: f32,
	h: f32,
}

use std::env;

fn main() {
	let args: Vec<String> = env::args().collect();
	
	let rom_path = &args[1];
	
	
    let (mut rl, thread) = raylib::init()
        .size(840, 500) //.resizable()
        .title("Chip-8 TAS emu (raylib)")
        .build();

    //let mut cpu_paused = true;
    let mut to_be_frame_step: i32 = 0;
    let mut chip8 = chip8::load_values(&rom_path);
	
	let mut filep = String::new();
	let mut should_show_rom_selection_window = false;
	let mut message = String::new();
	
    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        
        //let screen_width = d.get_screen_width() as f32;
        //let screen_height = d.get_screen_height() as f32;
        let screen_width = (d.get_screen_width() as f32 - 200.0);
        let screen_height = d.get_screen_height() as f32;
        
        let info_pane = Pane {x: screen_width, y: 0.0, w: 200.0, h: screen_height,};
        
        //println!("{:?},{:?}", screen_width, screen_height);
        d.clear_background(Color::BLACK);
        let screen_pane = Pane {x: 0.0, y: 0.0, w: screen_width, h: screen_width / 2.0};
        //d.draw_rectangle_rec(Rectangle::new(screen_pane.x,screen_pane.y,screen_pane.w,screen_pane.h), Color::GRAY);
        draw_screen(screen_pane, &chip8, &mut d);
        
        let compass_pane = Pane {x: 0.0, y: screen_width / 2.0, w: screen_width * 0.7, h: (screen_height - (screen_width / 2.0))*(3.5/4.0)};
        //d.draw_rectangle_rec(Rectangle::new(compass_pane.x,compass_pane.y,compass_pane.w,compass_pane.h), Color::BLUE);
         
        let emu_buttons_pane = Pane {x: 0.0, y: (screen_width / 2.0) + ((screen_height - (screen_width / 2.0))*(3.5/4.0)), w: screen_width * 0.7, h: screen_height - ((screen_width / 2.0) + ((screen_height - (screen_width / 2.0))*(3.5/4.0)))};
        //d.draw_rectangle_rec(Rectangle::new(emu_buttons_pane.x,emu_buttons_pane.y,emu_buttons_pane.w,emu_buttons_pane.h), Color::AQUA);
        draw_emu_buttons(emu_buttons_pane, &mut chip8, &mut d);
        
        let keypad_pane = Pane {x: screen_width * 0.7, y: screen_width / 2.0, w: screen_width * 0.3, h: screen_height - (screen_width / 2.0)};
        //d.draw_rectangle_rec(Rectangle::new(keypad_pane.x,keypad_pane.y,keypad_pane.w,keypad_pane.h), Color::GREEN);
        draw_keypad(keypad_pane, &mut chip8, &mut d);
        
        //d.clear_background(Color::BLACK);
			// d.draw_text("Hello, world!", 12, 12, 20, Color::WHITE);
        //d.draw_text(&format!("{:?}", to_be_frame_step), 12, 102, 20, Color::WHITE);
        //d.draw_text(&format!("{:?}", chip8.is_paused), 102, 102, 20, Color::WHITE);
        
        //chip8.bruh(5);
        //d.gui_toggle(Rectangle::new(0.0,300.0, 20.0,20.0), "1", &mut chip8.keypad[0]);
        
        //(pane: Pane, chip8: &mut chip8::Chip8, d: &mut RaylibDrawHandle, to_be_frame_step: &mut i32)
        draw_compass(compass_pane, &mut chip8, &mut d, &mut to_be_frame_step);
        //draw_opcode_step_ui(256.0, 0.0, &mut d, &mut cpu_paused, &mut to_be_frame_step);
        //draw_info(0, 150, &chip8, &mut d);
        //d.draw_text(&format!("{:?}", to_be_frame_step), 12, 102, 20, Color::BLUE);
        //d.draw_text(&format!("{:?}", chip8.program_counter), 12, 152, 20, Color::BLUE);
        //d.draw_text(&format!("{:X}", chip8.opcode), 12, 202, 20, Color::BLUE);
        
        if !chip8.is_paused {
			chip8.instructions_step();
		}
        //println!("{:?}", chip8.keypad);
    }
}
