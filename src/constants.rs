pub mod file_extensions {
    pub mod audio {
        pub const DEFAULTMUSICEXTENSION: &str = FLACEXTENSION;
        pub const FLACEXTENSION: &str = ".flac";
        pub const WAVEXTENSION: &str = ".wav";
        pub const MPTHREEEXTENSION: &str = ".mp3";
    }

    pub mod image {
        pub const JPGEXTENSION: &str = ".jpg";
        pub const JPEGEXTENSION: &str = ".jpeg";
        pub const PNGEXTENSION: &str = ".png";
    }
}

pub mod song_event {
    /// Song Event Type - PLAY
    pub const SONG_EVENT_TYPE_PLAY: &str = "PLAY";
    /// Song Event Type - PAUSE
    pub const SONG_EVENT_TYPE_PAUSE: &str = "PAUSE";
    /// Song Event Type - NEXT
    pub const SONG_EVENT_TYPE_NEXT: &str = "NEXT";
}

pub mod access_level {
    pub const PUBLIC: &str = "PUBLIC";
    pub const PRIVATE: &str = "PRIVATE";
}

/// Contains constants for the statuses of the song queue process
pub mod song_queue {
    /// Queued song still requires data
    pub const PENDING: &str = "PENDING";
    /// Ready for the service to parse the queued song
    pub const READY: &str = "READY";
    /// Currently processing song in queue
    pub const PROCESSING: &str = "PROCESSING";
    /// Song uploaded, Coverart uploaded, metadata applied, and cover art applied
    pub const DONE: &str = "DONE";
}

pub mod token {
    pub const TOKEN_TYPE: &str = "JWT";
}

pub mod error {
    pub const DIRECTORY_NOT_INITIALIZED: &str = "Directory has not been initialized";
    pub const FILENAME_NOT_INITIALIZED: &str = "Filename has not bee initialized";
    pub const LAST_CHARACTER_IN_DIRECTORY: &str = "Could not access last character of directory";
}
