use std::io::Read;

use crate::{coverart, song};

pub enum File {
    Song(song::Song),
    CoverArt(coverart::CoverArt),
}

/// Gets the raw data of a File (coverart or song)
pub fn to_data(file: &File) -> Result<Vec<u8>, std::io::Error> {
    match file {
        File::Song(song) => match song.song_path() {
            Ok(path) => get_data_from_file(&path),
            Err(err) => Err(err),
        },
        File::CoverArt(coverart) => match coverart.get_path() {
            Ok(path) => get_data_from_file(&path),
            Err(err) => Err(err),
        },
    }
}

/// Gets a collection of u8 from a path
pub fn get_data_from_file(path: &str) -> Result<Vec<u8>, std::io::Error> {
    let mut data: Vec<u8> = Vec::new();
    let mut file = std::fs::File::open(path)?;
    match file.read_to_end(&mut data) {
        Ok(_) => Ok(data),
        Err(err) => Err(err),
    }
}

pub mod media {
    use std::io::Write;

    use serde::Serialize;

    pub trait MetadataJson {
        fn to_metadata_json(&self, pretty: bool) -> Result<String, serde_json::Error>
        where
            Self: Serialize,
        {
            if pretty {
                serde_json::to_string_pretty(self)
            } else {
                serde_json::to_string(&self)
            }
        }
    }

    pub trait MediaFile {
        fn concatenate_path(
            &self,
            directory: &str,
            filename: &str,
        ) -> Result<String, std::io::Error> {
            let last_index = directory.len() - 1;

            match crate::util::concatenate_path(directory, filename, last_index) {
                Ok(path) => Ok(path),
                Err(err) => Err(err),
            }
        }

        fn remove_from_fs(&self, path: &str) -> Result<(), std::io::Error> {
            let p = std::path::Path::new(path);
            if p.exists() {
                match std::fs::remove_file(p) {
                    Ok(_) => Ok(()),
                    Err(err) => Err(err),
                }
            } else {
                Err(std::io::Error::other(
                    "Cannot delete file that does not exist",
                ))
            }
        }

        fn save_to_fs(&self, path: &str, data: &[u8]) -> Result<(), std::io::Error> {
            match std::fs::File::create(path) {
                Ok(mut file) => match file.write_all(data) {
                    Ok(_) => Ok(()),
                    Err(err) => Err(err),
                },
                Err(err) => Err(err),
            }
        }
    }
}
