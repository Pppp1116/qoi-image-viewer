use crate::header::{Header, upload_image};
use error::Result;
use raylib::{drawing::RaylibDraw, ffi::Color};
use std::{fs::File, io::Read, path::Path};

use thiserror;

use crate::error::AppError::{self, MissingArgs};

pub mod error;
mod header;

fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<String>>();

    let path = args.get(1).ok_or(MissingArgs)?;
    let path = Path::new(path);
    let file_name = path.file_name().ok_or(MissingArgs)?;

    let contents = read_file(path)?;
    let mut contents_slice = contents.as_slice();

    let header = Header::new(&mut contents_slice)?;

    let pixels = header.decode(&mut contents_slice)?;

    let (mut rl, thread) = raylib::init()
        .size(header.width as i32, header.height as i32)
        .title(&file_name.to_str().unwrap())
        .build();

    let texture = upload_image(header.width as i32, header.height as i32, &pixels);

    rl.set_target_fps(60);
    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }

    Ok(())
}

fn read_file(path: &Path) -> Result<Vec<u8>> {
    if !path.exists() {
        return Err(AppError::PathNotExist);
    }
    let mut file = File::open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;

    Ok(contents)
}
