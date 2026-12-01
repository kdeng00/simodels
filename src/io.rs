use std::io::Read;

use crate::{coverart,song};

pub enum File {
    Song(song::Song),
    CoverArt(coverart::CoverArt),
}


/// Gets the raw data of a File (coverart or song)
pub fn to_data(file: &File) -> Result<Vec<u8>, std::io::Error> {
    match file {
        File::Song(song) => match song.song_path() {
            Ok(path) => {
                get_data_from_file(&path)
            },
            Err(err) => Err(err)
        },
        File::CoverArt(coverart) => match coverart.get_path() {
            Ok(path) => {
                get_data_from_file(&path)
            },
            Err(err) => Err(err),
        },
    }
}

fn get_data_from_file(path: &str) -> Result<Vec<u8>, std::io::Error> {
    let mut data: Vec<u8> = Vec::new();
                let mut file = std::fs::File::open(path)?;
                match file.read_to_end(&mut data) {
                    Ok(_) => Ok(data),
                    Err(err) => Err(err)
                }
}
