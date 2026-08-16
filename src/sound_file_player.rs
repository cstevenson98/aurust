use rodio::{Decoder, MixerDeviceSink, Player};
use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

pub enum Transport {
    Paused,
    Playing,
}

pub enum Playback {
    Idle,
    Loaded {
        source_path: PathBuf,
        transport: Transport,
    },
}

pub struct SoundFilePlayer {
    player: Player,
    stream_handle: MixerDeviceSink,
    playback: Playback,
}

impl SoundFilePlayer {
    pub fn new(source_path: Option<PathBuf>) -> io::Result<Self> {
        let stream_handle = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| io::Error::other(e.to_string()))?;

        let player = Player::connect_new(stream_handle.mixer());
        player.set_volume(0.6);

        let playback = match source_path {
            None => Playback::Idle,
            Some(path) => {
                let source = Self::decode_file(&path)?;
                player.append(source);
                Playback::Loaded {
                    source_path: path,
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

    fn decode_file(path: &Path) -> io::Result<Decoder<io::BufReader<File>>> {
        let file = File::open(path).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("failed to open '{}': {e}", path.display()),
            )
        })?;
        Decoder::try_from(file).map_err(|e| io::Error::other(e.to_string()))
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

    pub fn switch_file(&mut self, path: PathBuf) -> io::Result<()> {
        let source = Self::decode_file(&path)?;
        self.player.clear();
        self.player.append(source);
        self.player.play();
        self.playback = Playback::Loaded {
            source_path: path,
            transport: Transport::Playing,
        };
        Ok(())
    }
}
