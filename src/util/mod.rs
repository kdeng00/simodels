pub fn concatenate_path(
    directory: &str,
    filename: &str,
    last_index: usize,
) -> Result<String, std::io::Error> {
    if let Some(character) = directory.chars().nth(last_index) {
        let buffer: String = if character != '/' {
            format!("{directory}/")
        } else {
            String::from(directory)
        };

        Ok(format!("{buffer}{filename}"))
    } else {
        Err(std::io::Error::other(
            crate::constants::error::LAST_CHARACTER_IN_DIRECTORY,
        ))
    }
}


pub mod generation {
    pub use rand::RngExt;

    /// Used for generating strings
    pub const RANDOM_CHARS: &str = "abcdefghij0123456789";

    /// default filename length
    pub const FILENAME_LENGTH: i32 = 16;

    pub fn random_range() -> rand::rngs::ThreadRng {
        rand::rng()
    }

    pub fn generate_filename(filename_pre: &str, file_extension: &str) -> String {
        let mut filename = filename_pre.to_string();
        let some_chars: String = RANDOM_CHARS.to_string();
        let some_chars_length = some_chars.len();
        let mut rng = random_range();

        for _ in 0..FILENAME_LENGTH {
            let index = rng.random_range(0..=some_chars_length);
            let rando_char = some_chars.chars().nth(index);

            if let Some(c) = rando_char {
                filename.push(c);
            }
        }

        format!("{filename}{file_extension}")
    }
}
