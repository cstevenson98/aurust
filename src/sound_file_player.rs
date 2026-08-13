use rodio::{Decoder, MixerDeviceSink, Player};
use std::{fs::File, io};

pub enum Transport {
    Paused,
    Playing,
}

pub enum Playback {
    Idle,
    Loaded {
        source_path: String,
        transport: Transport,
    },
}

pub struct SoundFilePlayer {
    player: Player,
    stream_handle: MixerDeviceSink,
    playback: Playback,
}

impl SoundFilePlayer {
    pub fn new(source_path: Option<String>) -> io::Result<Self> {
        // A stream handle is used to play the sound file, it acquires the default audio device.
        let stream_handle = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| io::Error::other(e.to_string()))?;

        // A player is used to play the sound file, it is connected to the stream handle.
        let player = Player::connect_new(stream_handle.mixer());

        // Set the volume of the player to 60%.
        player.set_volume(0.6);

        let playback = match source_path.as_ref() {
            None => Playback::Idle,
            Some(path) => {
                // If a source path is provided, open the file and append the source to the player.
                let file = File::open(path).map_err(|e| {
                    io::Error::new(e.kind(), format!("failed to open '{path}': {e}"))
                })?;
                // Fully decode the file into a source.
                let source =
                    Decoder::try_from(file).map_err(|e| io::Error::other(e.to_string()))?;
                player.append(source);
                Playback::Loaded {
                    source_path: path.to_string(),
                    transport: Transport::Playing,
                }
            }
        };

        Ok(Self {
            player,
            stream_handle,
            playback,
        })
    }

    pub fn status(&self) -> &str {
        match &self.playback {
            Playback::Loaded { transport, .. } => match transport {
                Transport::Playing => "Playing",
                Transport::Paused => "Paused",
            },
            Playback::Idle => "Idle",
        }
    }

    pub fn toggle(&mut self) {
        match &mut self.playback {
            Playback::Loaded { transport, .. } => {
                *transport = match *transport {
                    Transport::Playing => {
                        self.player.pause();
                        Transport::Paused
                    }
                    Transport::Paused => {
                        self.player.play();
                        Transport::Playing
                    }
                };
            }
            Playback::Idle => {}
        }
    }
}
