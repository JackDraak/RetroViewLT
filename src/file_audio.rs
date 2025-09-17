//! File-based audio input using Symphonia
//!
//! This module provides audio file decoding and playback functionality using the Symphonia
//! audio decoding library. It supports multiple audio formats including MP3, FLAC, WAV, and OGG.

#[cfg(feature = "file")]
use symphonia::core::audio::{AudioBufferRef, Signal};
#[cfg(feature = "file")]
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL};
#[cfg(feature = "file")]
use symphonia::core::errors::Error as SymphoniaError;
#[cfg(feature = "file")]
use symphonia::core::formats::{FormatOptions, FormatReader};
#[cfg(feature = "file")]
use symphonia::core::io::MediaSourceStream;
#[cfg(feature = "file")]
use symphonia::core::meta::MetadataOptions;
#[cfg(feature = "file")]
use symphonia::core::probe::Hint;

use std::collections::VecDeque;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::demo::DemoAudioSource;
use crate::error::{RetroViewError, RetroViewResult};

/// Retry helper for I/O operations that might fail temporarily
fn retry_io_operation<T, F>(operation: F, max_retries: u32, base_delay_ms: u64, verbose: bool) -> std::io::Result<T>
where
    F: Fn() -> std::io::Result<T>,
{
    let mut last_error = None;

    for attempt in 0..=max_retries {
        match operation() {
            Ok(result) => return Ok(result),
            Err(e) => {
                last_error = Some(e);

                // Don't retry on certain error types that are unlikely to be temporary
                if let Some(ref err) = last_error {
                    match err.kind() {
                        std::io::ErrorKind::NotFound |
                        std::io::ErrorKind::PermissionDenied |
                        std::io::ErrorKind::InvalidInput => {
                            // These errors are unlikely to be temporary
                            break;
                        },
                        _ => {
                            // Other errors might be temporary, continue retrying
                        }
                    }
                }

                // If this isn't the last attempt, wait and retry
                if attempt < max_retries {
                    let delay = base_delay_ms * (1 << attempt).min(8); // Exponential backoff, max 8x base
                    if verbose {
                        eprintln!("I/O operation failed (attempt {}/{}), retrying in {}ms: {}",
                                 attempt + 1, max_retries + 1, delay, last_error.as_ref().unwrap());
                    }
                    thread::sleep(Duration::from_millis(delay));
                }
            }
        }
    }

    // All retries exhausted, return the last error
    Err(last_error.unwrap())
}

/// Audio input trait for consistent interface across different audio sources
pub trait AudioInput {
    /// Get the next buffer of audio samples
    fn get_samples(&mut self, buffer: &mut [f32]) -> RetroViewResult<usize>;

    /// Check if the audio source has finished playing
    fn is_finished(&self) -> bool;

    /// Get current playback time in seconds
    fn get_time(&self) -> f32;

    /// Reset/restart playback from the beginning
    #[allow(dead_code)] // Used in AudioSource implementation
    fn reset(&mut self) -> RetroViewResult<()>;
}

/// Audio source enumeration supporting different input types
pub enum AudioSource {
    /// Demo mode with procedural audio generation
    Demo(DemoAudioSource),
    /// Single file playback
    #[cfg(feature = "file")]
    File(FilePlayer),
    /// Folder/playlist playback
    #[cfg(feature = "file")]
    Folder(PlaylistPlayer),
}

impl AudioInput for AudioSource {
    fn get_samples(&mut self, buffer: &mut [f32]) -> RetroViewResult<usize> {
        match self {
            AudioSource::Demo(source) => {
                let samples = source.next_buffer();
                let copy_len = samples.len().min(buffer.len());
                buffer[..copy_len].copy_from_slice(&samples[..copy_len]);
                Ok(copy_len)
            },
            #[cfg(feature = "file")]
            AudioSource::File(player) => player.get_samples(buffer),
            #[cfg(feature = "file")]
            AudioSource::Folder(playlist) => playlist.get_samples(buffer),
        }
    }

    fn is_finished(&self) -> bool {
        match self {
            AudioSource::Demo(_) => false, // Demo never finishes
            #[cfg(feature = "file")]
            AudioSource::File(player) => player.is_finished(),
            #[cfg(feature = "file")]
            AudioSource::Folder(playlist) => playlist.is_finished(),
        }
    }

    fn get_time(&self) -> f32 {
        match self {
            AudioSource::Demo(source) => source.get_time(),
            #[cfg(feature = "file")]
            AudioSource::File(player) => player.get_time(),
            #[cfg(feature = "file")]
            AudioSource::Folder(playlist) => playlist.get_time(),
        }
    }

    fn reset(&mut self) -> RetroViewResult<()> {
        match self {
            AudioSource::Demo(source) => {
                source.reset();
                Ok(())
            },
            #[cfg(feature = "file")]
            AudioSource::File(player) => player.reset(),
            #[cfg(feature = "file")]
            AudioSource::Folder(playlist) => playlist.reset(),
        }
    }
}


/// File player for single audio file playback using Symphonia
#[cfg(feature = "file")]
pub struct FilePlayer {
    decoder: Box<dyn Decoder>,
    format: Box<dyn FormatReader>,
    track_id: u32,
    sample_rate: u32,
    buffer: Vec<f32>,
    buffer_pos: usize,
    finished: bool,
    samples_played: u64,
    #[allow(dead_code)] // Used in reset functionality
    file_path: PathBuf,
    #[allow(dead_code)] // Used in reset functionality
    verbose: bool,
}

#[cfg(feature = "file")]
impl FilePlayer {
    /// Create a new file player for the given audio file
    pub fn new(file_path: &Path, verbose: bool) -> RetroViewResult<Self> {
        // Open the file with retry logic for temporary failures
        let file = retry_io_operation(
            || File::open(file_path),
            3, // Max 3 retries
            50, // Start with 50ms delay
            verbose
        ).map_err(RetroViewError::IoError)?;

        // Create the media source stream
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        // Create a probe hint using the file extension
        let mut hint = Hint::new();
        if let Some(extension) = file_path.extension() {
            if let Some(extension_str) = extension.to_str() {
                hint.with_extension(extension_str);
            }
        }

        // Use the default options for metadata and format
        let meta_opts: MetadataOptions = Default::default();
        let fmt_opts: FormatOptions = Default::default();

        // Use the default probe (should include all registered formats)
        let probe = symphonia::default::get_probe();

        // Add debug information for troubleshooting
        if verbose {
            eprintln!("Attempting to probe file: {}", file_path.display());
            eprintln!("Hint extension: {:?}", hint);
        }

        // Probe the media source
        let probed = probe
            .format(&hint, mss, &fmt_opts, &meta_opts)
            .map_err(|e| RetroViewError::AudioError(format!("Failed to probe file: {}", e)))?;

        // Get the instantiated format reader
        let format = probed.format;

        // Find the first audio track with a known (decodeable) codec
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or_else(|| RetroViewError::AudioError("No supported audio tracks found".to_string()))?;

        // Use the default options for the decoder
        let dec_opts: DecoderOptions = Default::default();

        // Create a decoder for the track
        let decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &dec_opts)
            .map_err(|e| RetroViewError::AudioError(format!("Failed to create decoder: {}", e)))?;

        let track_id = track.id;
        let sample_rate = track.codec_params.sample_rate.unwrap_or(44100);

        Ok(Self {
            decoder,
            format,
            track_id,
            sample_rate,
            buffer: Vec::new(),
            buffer_pos: 0,
            finished: false,
            samples_played: 0,
            file_path: file_path.to_path_buf(),
            verbose,
        })
    }

    /// Decode the next packet and fill internal buffer
    fn decode_next_packet(&mut self) -> RetroViewResult<bool> {
        if self.finished {
            return Ok(false);
        }

        // Get the next packet from the media format
        let packet = match self.format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::ResetRequired) => {
                // The track list has been changed. Re-examine it and create a new set of decoders,
                // then restart the decode loop. This is an advanced feature that most music players
                // don't need to support.
                return Err(RetroViewError::AudioError("Reset required - not supported".to_string()));
            },
            Err(SymphoniaError::IoError(err)) => {
                if err.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.finished = true;
                    return Ok(false);
                }
                return Err(RetroViewError::AudioError(format!("IO error: {}", err)));
            },
            Err(err) => {
                return Err(RetroViewError::AudioError(format!("Decode error: {}", err)));
            }
        };

        // If the packet does not belong to the selected track, skip over it
        if packet.track_id() != self.track_id {
            return Ok(true); // Continue decoding
        }

        // Decode the packet into audio samples
        match self.decoder.decode(&packet) {
            Ok(audio_buf) => {
                // Convert the audio buffer to f32 samples inline
                match audio_buf {
                    AudioBufferRef::F32(buf) => {
                        let samples = buf.chan(0); // Use first channel
                        self.buffer.extend_from_slice(samples);
                    },
                    AudioBufferRef::U8(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push((sample as f32 - 128.0) / 128.0);
                        }
                    },
                    AudioBufferRef::U16(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push((sample as f32 - 32768.0) / 32768.0);
                        }
                    },
                    AudioBufferRef::U24(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample.inner() as f32 / 8388608.0);
                        }
                    },
                    AudioBufferRef::U32(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push((sample as f32 - 2147483648.0) / 2147483648.0);
                        }
                    },
                    AudioBufferRef::S8(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample as f32 / 128.0);
                        }
                    },
                    AudioBufferRef::S16(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample as f32 / 32768.0);
                        }
                    },
                    AudioBufferRef::S24(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample.inner() as f32 / 8388608.0);
                        }
                    },
                    AudioBufferRef::S32(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample as f32 / 2147483648.0);
                        }
                    },
                    AudioBufferRef::F64(buf) => {
                        let samples = buf.chan(0);
                        for &sample in samples {
                            self.buffer.push(sample as f32);
                        }
                    },
                }
                Ok(true)
            },
            Err(SymphoniaError::IoError(err)) => {
                if err.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.finished = true;
                    Ok(false)
                } else {
                    Err(RetroViewError::AudioError(format!("Decode IO error: {}", err)))
                }
            },
            Err(SymphoniaError::DecodeError(err)) => {
                // Decode errors are not fatal. Print a warning and try to decode the next packet
                eprintln!("Warning: decode error: {}", err);
                Ok(true) // Continue decoding
            },
            Err(err) => {
                Err(RetroViewError::AudioError(format!("Decode error: {}", err)))
            }
        }
    }

}

#[cfg(feature = "file")]
impl AudioInput for FilePlayer {
    fn get_samples(&mut self, buffer: &mut [f32]) -> RetroViewResult<usize> {
        let mut filled = 0;

        while filled < buffer.len() && !self.finished {
            // If we need more data in our buffer, decode next packet
            if self.buffer_pos >= self.buffer.len() {
                self.buffer.clear();
                self.buffer_pos = 0;

                if !self.decode_next_packet()? {
                    break; // End of file
                }
            }

            // Copy available samples to output buffer
            let available = self.buffer.len() - self.buffer_pos;
            let needed = buffer.len() - filled;
            let copy_len = available.min(needed);

            if copy_len > 0 {
                buffer[filled..filled + copy_len]
                    .copy_from_slice(&self.buffer[self.buffer_pos..self.buffer_pos + copy_len]);
                self.buffer_pos += copy_len;
                filled += copy_len;
                self.samples_played += copy_len as u64;
            }
        }

        Ok(filled)
    }


    fn is_finished(&self) -> bool {
        self.finished && self.buffer_pos >= self.buffer.len()
    }

    fn get_time(&self) -> f32 {
        self.samples_played as f32 / self.sample_rate as f32
    }

    fn reset(&mut self) -> RetroViewResult<()> {
        // Create a new file player to reset everything
        let new_player = Self::new(&self.file_path, self.verbose)?;

        // Replace current state with fresh state
        self.decoder = new_player.decoder;
        self.format = new_player.format;
        self.track_id = new_player.track_id;
        self.sample_rate = new_player.sample_rate;
        self.buffer.clear();
        self.buffer_pos = 0;
        self.finished = false;
        self.samples_played = 0;

        if self.verbose {
            println!("FilePlayer reset to beginning");
        }

        Ok(())
    }

}

/// Playlist player for folder-based audio playback
#[cfg(feature = "file")]
pub struct PlaylistPlayer {
    playlist: VecDeque<PathBuf>,
    current_player: Option<FilePlayer>,
    current_index: usize,
    repeat: bool,
    finished: bool,
}

#[cfg(feature = "file")]
impl PlaylistPlayer {
    /// Create a new playlist player from a folder
    pub fn from_folder(folder_path: &Path, shuffle: bool, repeat: bool) -> RetroViewResult<Self> {
        let mut playlist = VecDeque::new();

        // Scan folder for audio files
        Self::scan_folder_recursive(folder_path, &mut playlist)?;

        if playlist.is_empty() {
            return Err(RetroViewError::AudioError("No audio files found in folder".to_string()));
        }

        let mut player = Self {
            playlist,
            current_player: None,
            current_index: 0,
            repeat,
            finished: false,
        };

        // Shuffle if requested
        if shuffle {
            player.shuffle_playlist();
        }

        // Load first track
        player.load_current_track()?;

        Ok(player)
    }

    /// Recursively scan folder for audio files
    fn scan_folder_recursive(folder: &Path, playlist: &mut VecDeque<PathBuf>) -> RetroViewResult<()> {
        let entries = retry_io_operation(
            || std::fs::read_dir(folder),
            2, // Max 2 retries for directory operations
            100, // 100ms base delay
            false // Don't spam console during folder scanning
        ).map_err(RetroViewError::IoError)?;

        for entry_result in entries {
            let entry = match entry_result {
                Ok(entry) => entry,
                Err(e) => {
                    // Skip problematic directory entries instead of failing entire scan
                    eprintln!("Warning: Failed to read directory entry in {:?}: {}", folder, e);
                    continue;
                }
            };

            // Get path with retry logic for metadata operations
            let path = entry.path();

            // Check if it's a directory with retry for metadata access
            let is_dir = retry_io_operation(
                || {
                    if path.is_dir() {
                        Ok(true)
                    } else if path.is_file() {
                        Ok(false)
                    } else {
                        Err(std::io::Error::other("Failed to determine file type"))
                    }
                },
                1, // Only 1 retry for metadata
                50,
                false
            ).unwrap_or(false); // If we can't determine, assume it's not a directory

            if is_dir {
                // Recursively scan subdirectories with graceful error handling
                if let Err(e) = Self::scan_folder_recursive(&path, playlist) {
                    // Don't fail the entire scan if one subdirectory has issues
                    eprintln!("Warning: Failed to scan subdirectory {:?}: {}", path, e);
                    // Continue scanning other directories
                }
            } else if let Some(extension) = path.extension() {
                // Check if it's a supported audio file
                if let Some(ext_str) = extension.to_str() {
                    match ext_str.to_lowercase().as_str() {
                        "mp3" | "flac" | "wav" | "ogg" => {
                            playlist.push_back(path);
                        },
                        _ => {} // Ignore unsupported files
                    }
                }
            }
        }

        Ok(())
    }

    /// Shuffle the playlist
    fn shuffle_playlist(&mut self) {
        // Simple shuffle using time-based seed
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        let mut temp_vec: Vec<_> = self.playlist.drain(..).collect();

        // Fisher-Yates shuffle with simple LCG random
        let mut rng = seed;
        for i in (1..temp_vec.len()).rev() {
            rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
            let j = (rng % (i as u64 + 1)) as usize;
            temp_vec.swap(i, j);
        }

        self.playlist.extend(temp_vec);
    }

    /// Load the current track
    fn load_current_track(&mut self) -> RetroViewResult<()> {
        if self.current_index >= self.playlist.len() {
            if self.repeat {
                self.current_index = 0;
            } else {
                self.finished = true;
                return Ok(());
            }
        }

        if let Some(track_path) = self.playlist.get(self.current_index) {
            match FilePlayer::new(track_path, false) { // TODO: pass verbose flag
                Ok(player) => {
                    self.current_player = Some(player);
                    Ok(())
                },
                Err(e) => {
                    eprintln!("Warning: Failed to load track {:?}: {}", track_path, e);

                    // Try to skip to next track, but if we can't load any tracks,
                    // gracefully handle the error
                    match self.next_track() {
                        Ok(()) => Ok(()),
                        Err(_) => {
                            // If we can't load the next track either, mark as finished
                            // but continue gracefully rather than hard failure
                            eprintln!("Warning: Unable to load next track, marking playlist as finished");
                            self.finished = true;
                            Ok(())
                        }
                    }
                }
            }
        } else {
            self.finished = true;
            Ok(())
        }
    }

    /// Advance to next track
    pub fn next_track(&mut self) -> RetroViewResult<()> {
        self.current_index += 1;
        self.load_current_track()
    }


    /// Get current track information
    pub fn current_track(&self) -> Option<&Path> {
        self.playlist.get(self.current_index).map(|p| p.as_path())
    }

    /// Get playlist length
    pub fn playlist_len(&self) -> usize {
        self.playlist.len()
    }
}

#[cfg(feature = "file")]
impl AudioInput for PlaylistPlayer {
    fn get_samples(&mut self, buffer: &mut [f32]) -> RetroViewResult<usize> {
        if self.finished {
            return Ok(0);
        }

        if let Some(ref mut player) = self.current_player {
            let filled = player.get_samples(buffer)?;

            // If current track finished, advance to next
            if player.is_finished() {
                self.next_track()?;
            }

            Ok(filled)
        } else {
            Ok(0)
        }
    }


    fn is_finished(&self) -> bool {
        self.finished
    }

    fn get_time(&self) -> f32 {
        self.current_player
            .as_ref()
            .map(|p| p.get_time())
            .unwrap_or(0.0)
    }

    fn reset(&mut self) -> RetroViewResult<()> {
        // Reset to first track
        self.current_index = 0;
        self.finished = false;

        // Reload the first track
        self.load_current_track()?;

        Ok(())
    }

}

/// AudioInput implementation for DemoAudioSource
impl AudioInput for DemoAudioSource {
    fn get_samples(&mut self, buffer: &mut [f32]) -> RetroViewResult<usize> {
        let samples = self.next_buffer();
        let copy_len = samples.len().min(buffer.len());
        buffer[..copy_len].copy_from_slice(&samples[..copy_len]);
        Ok(copy_len)
    }

    fn is_finished(&self) -> bool {
        false // Demo never finishes
    }

    fn get_time(&self) -> f32 {
        self.get_time()
    }

    fn reset(&mut self) -> RetroViewResult<()> {
        self.reset();
        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_source_demo() {
        let demo_source = DemoAudioSource::new(44100.0, 512);
        let mut audio_source = AudioSource::Demo(demo_source);

        // Test that we can create a demo audio source
        assert!(!audio_source.is_finished());

        let mut buffer = vec![0.0; 256];
        let result = audio_source.get_samples(&mut buffer);
        assert!(result.is_ok());
    }

}