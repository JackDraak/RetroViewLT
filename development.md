# RetroView Development Plan

## Phase 1: Symphonia Integration for Music File Support

### Overview
Extend RetroView's current demo-mode audio generation to support real music files and folders using the Symphonia audio decoding library. This will transform the visualizer from a demonstration tool into a full-featured music visualizer.

### Current State Analysis
- **Audio Sources**: Currently only demo mode (procedural audio generation)
- **Dependencies**: Symphonia already included in Cargo.toml but not implemented
- **Architecture**: `AudioProcessor` designed for extensibility with `AudioSource` trait
- **Performance**: 60+ FPS with current demo audio pipeline

### Phase 1 Objectives
1. Implement file-based audio input using Symphonia
2. Support common audio formats (MP3, FLAC, WAV, OGG)
3. Add folder scanning and playlist functionality
4. Maintain current performance targets (60+ FPS)
5. Preserve existing demo mode functionality

## Technical Implementation Plan

### 1.1 Audio Source Architecture Enhancement (Days 1-2)

**Current Structure:**
```rust
// src/audio.rs - Existing demo mode only
pub struct MiniAudioProcessor {
    // Demo audio generation only
}
```

**Target Structure:**
```rust
// Enhanced audio source abstraction
pub enum AudioSource {
    Demo(DemoGenerator),
    File(FilePlayer),
    Folder(PlaylistPlayer),
}

pub trait AudioInput {
    fn get_samples(&mut self, buffer: &mut [f32]) -> Result<usize>;
    fn sample_rate(&self) -> u32;
    fn is_finished(&self) -> bool;
}
```

**Implementation Tasks:**
- [ ] Refactor existing `MiniAudioProcessor` to use `AudioSource` enum
- [ ] Create `FilePlayer` struct using Symphonia for file decoding
- [ ] Implement `PlaylistPlayer` for folder/playlist management
- [ ] Add audio format detection and validation
- [ ] Ensure thread-safe audio streaming architecture

### 1.2 Symphonia Integration (Days 2-3)

**File Formats to Support:**
- **MP3**: Most common format, high compatibility priority
- **FLAC**: Lossless, audiophile preference
- **WAV**: Uncompressed, guaranteed compatibility
- **OGG Vorbis**: Open source alternative to MP3

**Core Implementation:**
```rust
// src/file_audio.rs - New module
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;

pub struct FilePlayer {
    decoder: Box<dyn Decoder>,
    format: Box<dyn FormatReader>,
    track_id: u32,
    sample_buf: SampleBuffer<f32>,
    sample_rate: u32,
    channels: u32,
}

impl FilePlayer {
    pub fn new(file_path: &Path) -> Result<Self>;
    pub fn decode_next_frame(&mut self) -> Result<Option<&[f32]>>;
}
```

**Implementation Tasks:**
- [ ] Create `FilePlayer` with Symphonia decoder integration
- [ ] Implement sample rate conversion for consistent 44.1kHz output
- [ ] Add channel mixing (stereo → mono for FFT analysis)
- [ ] Handle format-specific decoder initialization
- [ ] Add robust error handling for corrupt/unsupported files

### 1.3 Playlist and Folder Support (Days 3-4)

**Folder Scanning Logic:**
```rust
// src/playlist.rs - New module
pub struct PlaylistPlayer {
    current_file: Option<FilePlayer>,
    playlist: VecDeque<PathBuf>,
    current_index: usize,
    shuffle: bool,
    repeat: bool,
}

impl PlaylistPlayer {
    pub fn from_folder(folder_path: &Path) -> Result<Self>;
    pub fn next_track(&mut self) -> Result<()>;
    pub fn previous_track(&mut self) -> Result<()>;
}
```

**Features to Implement:**
- [ ] Recursive folder scanning for audio files
- [ ] File extension filtering (.mp3, .flac, .wav, .ogg)
- [ ] Track advancement when file ends
- [ ] Shuffle and repeat modes
- [ ] Track metadata extraction (title, artist, duration)

### 1.4 CLI Integration (Day 4)

**Enhanced Command Line Interface:**
```bash
# File input examples
retroview --file /path/to/song.mp3
retroview --folder /path/to/music/
retroview --folder /path/to/music/ --shuffle
retroview --folder /path/to/music/ --repeat

# Existing demo mode preserved
retroview --demo  # or just retroview (default)
```

**CLI Arguments to Add:**
- [ ] `--file <path>`: Single file playback
- [ ] `--folder <path>`: Folder/playlist playback
- [ ] `--shuffle`: Random track order
- [ ] `--repeat`: Loop playlist when finished
- [ ] `--format <format>`: Force specific decoder (debugging)

### 1.5 Performance Optimization (Day 5)

**Performance Considerations:**
- **File I/O**: Stream from disk without blocking render thread
- **Decoding**: Decode ahead in background thread
- **Memory**: Limit decoded buffer size to prevent memory bloat
- **Format Conversion**: Minimize sample rate conversion overhead

**Architecture Changes:**
```rust
// Background decoding thread
pub struct StreamingAudioSource {
    decoded_buffer: Arc<Mutex<VecDeque<f32>>>,
    decoder_thread: JoinHandle<()>,
    current_samples: Vec<f32>,
}
```

**Optimization Tasks:**
- [ ] Implement background audio decoding thread
- [ ] Add buffering strategy for smooth playback
- [ ] Profile memory usage with large files
- [ ] Ensure FFT processing maintains 60+ FPS
- [ ] Add performance monitoring for file I/O

## Integration Testing Plan

### Test Cases to Implement:
1. **Format Compatibility**: Test each supported format (MP3, FLAC, WAV, OGG)
2. **Large Files**: Test with 10+ minute tracks
3. **Folder Scanning**: Test with 100+ file directories
4. **Error Handling**: Test with corrupt files, unsupported formats
5. **Performance**: Validate 60+ FPS with real audio files
6. **Memory Usage**: Ensure <50MB target maintained

### Test Files Structure:
```
tests/audio_samples/
├── test.mp3
├── test.flac
├── test.wav
├── test.ogg
├── corrupt.mp3
├── large_folder/
│   ├── 001_song.mp3
│   ├── 002_song.flac
│   └── ... (100+ files)
```

## Future Development Phases

### Phase 2: Advanced Audio Features (Post-Symphonia)
- **Real-time Audio Input**: CPAL integration for microphone/line-in
- **Audio Effects**: EQ, filters, dynamic range processing
- **Multi-channel Support**: 5.1 surround sound visualization
- **Network Streaming**: HTTP/streaming audio sources

### Phase 3: Enhanced Visualization
- **Custom Shaders**: User-defined WGSL effects
- **3D Visualization**: OpenGL/Vulkan integration
- **VR Support**: Immersive audio-visual experiences
- **Plugin Architecture**: External effect modules

### Phase 4: Production Features
- **MIDI Control**: Hardware controller integration
- **Performance Optimization**: GPU compute shaders
- **Export Capabilities**: Video recording of visualizations
- **Web Interface**: Browser-based remote control

## Success Metrics

### Phase 1 Completion Criteria:
- [ ] All audio formats (MP3, FLAC, WAV, OGG) working
- [ ] Folder scanning and playlist functionality
- [ ] 60+ FPS maintained with real audio files
- [ ] Memory usage <50MB for typical use cases
- [ ] Graceful error handling for all edge cases
- [ ] Complete documentation and examples

### Performance Targets:
- **File Loading**: <500ms for typical music files
- **Folder Scanning**: <2s for 100 files
- **Memory Usage**: <50MB total (including decoded buffers)
- **Frame Rate**: 60+ FPS sustained with file playback
- **Audio Latency**: <100ms from file to visualization

## Risk Assessment

### Technical Risks:
1. **Symphonia Complexity**: Learning curve for audio decoding
   - *Mitigation*: Start with simple WAV files, add formats incrementally
2. **Performance Impact**: File I/O affecting render performance
   - *Mitigation*: Background decoding thread with buffering
3. **Format Edge Cases**: Unusual sample rates, bit depths
   - *Mitigation*: Comprehensive test suite with real-world files

### Timeline Risks:
1. **Scope Creep**: Feature requests during development
   - *Mitigation*: Strict phase boundaries, defer non-essential features
2. **Integration Complexity**: Existing codebase modifications
   - *Mitigation*: Preserve existing demo mode, additive changes only

## Estimated Timeline: 5 Days

**Day 1**: Audio source architecture refactoring
**Day 2**: Basic Symphonia integration (WAV/MP3)
**Day 3**: Full format support + folder scanning
**Day 4**: CLI integration + playlist features
**Day 5**: Performance optimization + testing

## Dependencies

### Required Crates (Already in Cargo.toml):
- `symphonia` (0.5): Audio decoding
- `symphonia-codec-mp3`: MP3 support
- `symphonia-codec-vorbis`: OGG support
- `symphonia-format-ogg`: OGG container
- `symphonia-format-wav`: WAV support

### Development Dependencies:
- Test audio files in various formats
- Performance profiling tools
- Cross-platform testing environment

---

**Author**: JackDraak
**Project**: RetroView Audio Visualizer
**Version**: 1.1.0 Development Plan
**Last Updated**: 2025-09-16