mod audio;
mod console;
mod demo;
mod gpu;
mod error;
mod file_audio;

use audio::{AudioDataSharing, MiniAudioProcessor};
use console::ConsoleVisualizer;
use demo::DemoAudioSource;
use gpu::GpuVisualizer;
use error::{RetroViewError, RetroViewResult, validate_config, graceful_shutdown};
use file_audio::{AudioSource, AudioInput};
use std::env;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::thread;

/// Configuration structure for the RetroView audio visualizer application.
///
/// This struct contains all the configurable parameters that control the behavior
/// of the audio processing, visualization rendering, and performance characteristics.
///
/// # Examples
///
/// ```rust
/// use retroview::Config;
///
/// // Create default configuration
/// let config = Config::default();
///
/// // Create custom configuration
/// let custom_config = Config {
///     fft_size: 2048,
///     target_fps: 60,
///     gpu_mode: true,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// FFT window size for audio analysis (must be power of 2, range: 512-8192)
    pub fft_size: usize,
    /// Audio sample rate in Hz (typically 44100 or 48000)
    pub sample_rate: f32,
    /// Audio buffer size for processing chunks
    pub buffer_size: usize,
    /// Target frame rate for visualization (recommended: 60 FPS)
    pub target_fps: u32,
    /// Enable demo mode with procedural audio generation
    pub demo_mode: bool,
    /// Enable console/terminal visualization mode
    pub console_mode: bool,
    /// Enable GPU pixel buffer visualization mode
    pub gpu_mode: bool,
    /// Enable verbose logging output
    pub verbose: bool,
    /// Enable performance monitoring and statistics collection
    pub performance_monitor: bool,
    /// Audio file path for single file playback
    pub audio_file: Option<PathBuf>,
    /// Audio folder path for playlist playback
    pub audio_folder: Option<PathBuf>,
    /// Enable shuffle mode for playlist playback
    pub shuffle: bool,
    /// Enable repeat mode for playlist playback
    pub repeat: bool,
}

/// Performance statistics structure for monitoring application performance.
///
/// Collects timing data, frame rate statistics, and memory usage information
/// to help optimize performance and diagnose performance bottlenecks.
///
/// # Examples
///
/// ```rust
/// use retroview::PerformanceStats;
///
/// let mut stats = PerformanceStats::default();
/// stats.total_frames += 1;
///
/// if !stats.frame_times.is_empty() {
///     let avg_frame_time = stats.frame_times.iter().sum::<std::time::Duration>() / stats.frame_times.len() as u32;
///     println!("Average frame time: {:?}", avg_frame_time);
/// }
/// ```
#[derive(Debug, Default)]
pub struct PerformanceStats {
    /// Collection of frame timing measurements for performance analysis
    pub frame_times: Vec<Duration>,
    /// Collection of audio processing timing measurements
    pub audio_times: Vec<Duration>,
    /// Collection of rendering timing measurements
    pub render_times: Vec<Duration>,
    /// Count of frames that exceeded the target frame time
    pub missed_frames: u64,
    /// Total number of frames processed
    pub total_frames: u64,
    /// Peak memory usage observed during execution (in bytes)
    pub peak_memory_usage: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fft_size: 1024,        // Configurable FFT window (512-8192)
            sample_rate: 44100.0,  // Standard audio sample rate
            buffer_size: 512,      // Audio buffer size
            target_fps: 60,        // Target 60 FPS
            demo_mode: true,       // Default to demo mode
            console_mode: true,    // Default to console visualization
            gpu_mode: false,       // GPU mode disabled by default
            verbose: false,
            performance_monitor: false, // Performance monitoring disabled by default
            audio_file: None,      // No file input by default
            audio_folder: None,    // No folder input by default
            shuffle: false,        // Shuffle disabled by default
            repeat: false,         // Repeat disabled by default
        }
    }
}

impl Config {
    /// Parse command line arguments and create a configuration.
    ///
    /// Parses command line arguments to configure the application behavior.
    /// Supports various options for FFT size, sample rate, visualization modes,
    /// and performance monitoring.
    ///
    /// # Supported Arguments
    ///
    /// - `--fft-size <SIZE>`: FFT window size (512, 1024, 2048, 4096, 8192)
    /// - `--sample-rate <RATE>`: Audio sample rate in Hz
    /// - `--buffer-size <SIZE>`: Audio buffer size
    /// - `--fps <FPS>`: Target frame rate (1-120)
    /// - `--console`: Enable console visualization mode
    /// - `--gpu`: Enable GPU visualization mode
    /// - `--demo`: Enable demo mode (default)
    /// - `--verbose`: Enable verbose output
    /// - `--performance`: Enable performance monitoring
    /// - `--file <PATH>`: Single audio file playback
    /// - `--folder <PATH>`: Folder/playlist playback
    /// - `--shuffle`: Enable shuffle mode for playlists
    /// - `--repeat`: Enable repeat mode for playlists
    /// - `--help`: Show help message
    ///
    /// # Returns
    ///
    /// A `Config` instance with settings based on command line arguments.
    ///
    /// # Examples
    ///
    /// ```bash
    /// retroview --gpu --fft-size 2048 --fps 60 --verbose
    /// ```
    pub fn from_args() -> Self {
        let args: Vec<String> = env::args().collect();
        let mut config = Config::default();

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--fft-size" => {
                    if i + 1 < args.len() {
                        if let Ok(size) = args[i + 1].parse::<usize>() {
                            // Validate FFT size is power of 2 and in range
                            if size.is_power_of_two() && (512..=8192).contains(&size) {
                                config.fft_size = size;
                            } else {
                                eprintln!("Warning: Invalid FFT size {}. Using default {}.", size, config.fft_size);
                            }
                        }
                        i += 1;
                    }
                },
                "--sample-rate" => {
                    if i + 1 < args.len() {
                        if let Ok(rate) = args[i + 1].parse::<f32>() {
                            if rate > 0.0 {
                                config.sample_rate = rate;
                            }
                        }
                        i += 1;
                    }
                },
                "--buffer-size" => {
                    if i + 1 < args.len() {
                        if let Ok(size) = args[i + 1].parse::<usize>() {
                            if size > 0 {
                                config.buffer_size = size;
                            }
                        }
                        i += 1;
                    }
                },
                "--fps" => {
                    if i + 1 < args.len() {
                        if let Ok(fps) = args[i + 1].parse::<u32>() {
                            if fps > 0 && fps <= 120 {
                                config.target_fps = fps;
                            }
                        }
                        i += 1;
                    }
                },
                "--no-demo" => {
                    config.demo_mode = false;
                },
                "--demo" => {
                    config.demo_mode = true;
                },
                "--console" => {
                    config.console_mode = true;
                },
                "--no-console" => {
                    config.console_mode = false;
                },
                "--mode" => {
                    if i + 1 < args.len() {
                        match args[i + 1].as_str() {
                            "console" => {
                                config.console_mode = true;
                                config.gpu_mode = false;
                            },
                            "gpu" => {
                                config.gpu_mode = true;
                                config.console_mode = false;
                            },
                            _ => {
                                eprintln!("Unknown mode: {}. Valid modes: console, gpu", args[i + 1]);
                                print_help();
                                std::process::exit(1);
                            }
                        }
                        i += 1;
                    }
                },
                "--verbose" | "-v" => {
                    config.verbose = true;
                },
                "--performance" | "-p" => {
                    config.performance_monitor = true;
                },
                "--file" => {
                    if i + 1 < args.len() {
                        let file_path = PathBuf::from(&args[i + 1]);
                        if file_path.exists() && file_path.is_file() {
                            config.audio_file = Some(file_path);
                            config.demo_mode = false; // Disable demo when file is specified
                        } else {
                            eprintln!("Error: Audio file not found: {}", args[i + 1]);
                            print_help();
                            std::process::exit(1);
                        }
                        i += 1;
                    }
                },
                "--folder" => {
                    if i + 1 < args.len() {
                        let folder_path = PathBuf::from(&args[i + 1]);
                        if folder_path.exists() && folder_path.is_dir() {
                            config.audio_folder = Some(folder_path);
                            config.demo_mode = false; // Disable demo when folder is specified
                        } else {
                            eprintln!("Error: Audio folder not found: {}", args[i + 1]);
                            print_help();
                            std::process::exit(1);
                        }
                        i += 1;
                    }
                },
                "--shuffle" => {
                    config.shuffle = true;
                },
                "--repeat" => {
                    config.repeat = true;
                },
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                },
                _ => {
                    if args[i].starts_with('-') {
                        eprintln!("Unknown option: {}", args[i]);
                        print_help();
                        std::process::exit(1);
                    }
                }
            }
            i += 1;
        }

        config
    }
}

/// Print help message
fn print_help() {
    println!("RetroView Audio Visualizer v1.0.0");
    println!("Lean, high-performance real-time audio visualizer delivering 60 FPS mathematical graphics");
    println!();
    println!("USAGE:");
    println!("    retroview [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("    --fft-size <SIZE>      FFT window size (512-8192, power of 2) [default: 1024]");
    println!("    --sample-rate <RATE>   Audio sample rate in Hz [default: 44100]");
    println!("    --buffer-size <SIZE>   Audio buffer size [default: 512]");
    println!("    --fps <FPS>           Target frame rate (1-120) [default: 60]");
    println!("    --demo                Enable demo mode (default)");
    println!("    --no-demo             Disable demo mode");
    println!("    --console             Enable console visualization (default)");
    println!("    --no-console          Disable console visualization");
    println!("    --mode <MODE>         Visualization mode: console, gpu [default: console]");
    println!("    --verbose, -v         Enable verbose output");
    println!("    --performance, -p     Enable performance monitoring");
    println!("    --file <PATH>         Play single audio file");
    println!("    --folder <PATH>       Play audio files from folder");
    println!("    --shuffle             Enable shuffle mode for playlists");
    println!("    --repeat              Enable repeat mode for playlists");
    println!("    --help, -h            Print this help message");
    println!();
    println!("EXAMPLES:");
    println!("    retroview                               # Run with default settings (demo mode)");
    println!("    retroview --file song.mp3              # Play single audio file");
    println!("    retroview --folder ~/Music --shuffle   # Play folder with shuffle");
    println!("    retroview --folder ~/Music --repeat    # Play folder with repeat");
    println!("    retroview --fft-size 2048               # Use larger FFT window for better frequency resolution");
    println!("    retroview --fps 30 -v                  # Run at 30 FPS with verbose output");
    println!("    retroview --mode gpu                    # Run with GPU kaleidoscope visualization");
}

/// Print performance statistics
fn print_performance_stats(stats: &PerformanceStats, target_fps: u32) {
    if stats.frame_times.is_empty() {
        return;
    }

    // Calculate frame time statistics
    let avg_frame_time = stats.frame_times.iter().sum::<Duration>() / stats.frame_times.len() as u32;
    let max_frame_time = *stats.frame_times.iter().max().unwrap();
    let min_frame_time = *stats.frame_times.iter().min().unwrap();

    // Calculate actual FPS
    let actual_fps = if avg_frame_time.as_micros() > 0 {
        1_000_000.0 / avg_frame_time.as_micros() as f64
    } else {
        0.0
    };

    // Calculate frame drop percentage
    let frame_drop_percentage = if stats.total_frames > 0 {
        (stats.missed_frames as f64 / stats.total_frames as f64) * 100.0
    } else {
        0.0
    };

    // Render time statistics
    let avg_render_time = if !stats.render_times.is_empty() {
        stats.render_times.iter().sum::<Duration>() / stats.render_times.len() as u32
    } else {
        Duration::ZERO
    };

    println!("=== PERFORMANCE STATS ===");
    println!("Target FPS: {} | Actual FPS: {:.1}", target_fps, actual_fps);
    println!("Frame time - Avg: {:.2}ms | Min: {:.2}ms | Max: {:.2}ms",
             avg_frame_time.as_secs_f64() * 1000.0,
             min_frame_time.as_secs_f64() * 1000.0,
             max_frame_time.as_secs_f64() * 1000.0);
    println!("Render time - Avg: {:.2}ms", avg_render_time.as_secs_f64() * 1000.0);
    println!("Missed frames: {} ({:.1}%)", stats.missed_frames, frame_drop_percentage);
    println!("Total frames: {}", stats.total_frames);
    println!("========================");
}

/// Audio processing thread
fn audio_thread(config: Config, audio_data: AudioDataSharing) {
    let mut processor = MiniAudioProcessor::new(config.fft_size, config.sample_rate);

    // Create audio source based on configuration
    let mut audio_source = match create_audio_source(&config) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Failed to create audio source: {}", e);
            // Signal main thread to stop
            audio_data.stop();
            return;
        }
    };

    if config.verbose {
        println!("Audio thread started");
        println!("  FFT size: {}", config.fft_size);
        println!("  Sample rate: {} Hz", config.sample_rate);
        println!("  Buffer size: {}", config.buffer_size);
        match &audio_source {
            AudioSource::Demo(_) => println!("  Mode: Demo audio generation"),
            #[cfg(feature = "file")]
            AudioSource::File(_) => println!("  Mode: Single file playback"),
            #[cfg(feature = "file")]
            AudioSource::Folder(playlist) => {
                println!("  Mode: Folder playback ({} tracks)", playlist.playlist_len());
                if let Some(track) = playlist.current_track() {
                    println!("  Current track: {}", track.display());
                }
            },
        }
    }

    let mut sample_buffer = vec![0.0; config.buffer_size];

    while audio_data.is_running() {
        let start_time = Instant::now();

        // Get audio samples from current source
        match audio_source.get_samples(&mut sample_buffer) {
            Ok(samples_read) => {
                if samples_read > 0 {
                    let current_time = audio_source.get_time();

                    // Process samples through FFT (only use filled portion)
                    let audio_frame = processor.process_samples(&sample_buffer[..samples_read], current_time);

                    // Update shared audio data
                    audio_data.update_frame(audio_frame);
                } else if audio_source.is_finished() {
                    if config.verbose {
                        println!("Audio source finished");
                    }
                    break;
                }
            },
            Err(e) => {
                if config.verbose {
                    eprintln!("Audio source error: {}", e);
                }
                // Continue running, might be temporary error
            }
        }

        // Calculate processing time
        let processing_time = start_time.elapsed();

        if config.verbose && processing_time.as_millis() > 2 {
            println!("Audio processing took: {:?} (target: <2ms)", processing_time);
        }

        // Adaptive sleep based on target frame rate for better synchronization
        let target_audio_interval = Duration::from_micros(1_000_000 / (config.target_fps as u64 * 2)); // 2x frame rate for audio
        let actual_processing_time = start_time.elapsed();

        if actual_processing_time < target_audio_interval {
            thread::sleep(target_audio_interval - actual_processing_time);
        }
    }

    if config.verbose {
        println!("Audio thread stopped");
    }
}

/// Create audio source based on configuration with graceful fallback
fn create_audio_source(config: &Config) -> RetroViewResult<AudioSource> {
    #[cfg(feature = "file")]
    {
        if let Some(ref file_path) = config.audio_file {
            if config.verbose {
                println!("Loading audio file: {}", file_path.display());
            }
            match file_audio::FilePlayer::new(file_path, config.verbose) {
                Ok(file_player) => return Ok(AudioSource::File(file_player)),
                Err(e) => {
                    eprintln!("Warning: Failed to load audio file {:?}: {}", file_path, e);
                    eprintln!("Falling back to demo mode");
                }
            }
        }

        if let Some(ref folder_path) = config.audio_folder {
            if config.verbose {
                println!("Scanning audio folder: {}", folder_path.display());
            }
            match file_audio::PlaylistPlayer::from_folder(
                folder_path,
                config.shuffle,
                config.repeat
            ) {
                Ok(playlist_player) => return Ok(AudioSource::Folder(playlist_player)),
                Err(e) => {
                    eprintln!("Warning: Failed to scan audio folder {:?}: {}", folder_path, e);
                    eprintln!("Falling back to demo mode");
                }
            }
        }
    }

    // Default to demo mode (also serves as fallback when file operations fail)
    if config.verbose {
        println!("Using demo mode for audio generation");
    }
    let demo_source = DemoAudioSource::new(config.sample_rate, config.buffer_size);
    Ok(AudioSource::Demo(demo_source))
}

/// Main event loop with performance monitoring
fn main_loop(config: Config, audio_data: AudioDataSharing) -> Result<(), Box<dyn std::error::Error>> {
    let frame_duration = Duration::from_micros(1_000_000 / config.target_fps as u64);
    let mut frame_count = 0;
    let start_time = Instant::now();
    let mut performance_stats = PerformanceStats::default();

    // Initialize visualizers based on mode
    let mut console_visualizer = if config.console_mode {
        Some(ConsoleVisualizer::new()?)
    } else {
        None
    };

    let mut gpu_visualizer = if config.gpu_mode {
        Some(GpuVisualizer::new()?)
    } else {
        None
    };

    if config.verbose {
        println!("Main loop started");
        println!("  Target FPS: {}", config.target_fps);
        println!("  Frame duration: {:?}", frame_duration);
    }

    while audio_data.is_running() {
        let frame_start = Instant::now();

        // Get current audio frame
        if let Some(audio_frame) = audio_data.get_frame() {
            let render_start = Instant::now();

            // Console visualization (Phase 2)
            if let Some(ref mut visualizer) = console_visualizer {
                match visualizer.render(&audio_frame) {
                    Ok(_) => {},
                    Err(e) => {
                        if e.kind() == std::io::ErrorKind::Interrupted {
                            // User pressed 'q' to quit
                            break;
                        } else if e.kind() == std::io::ErrorKind::Unsupported {
                            // No terminal available, fallback to non-console mode
                            if config.verbose {
                                println!("Console visualization not available: {}", e);
                                println!("Falling back to non-console mode");
                            }
                            console_visualizer = None; // Disable console mode
                        } else if config.verbose {
                            eprintln!("Console render error: {}", e);
                        }
                    }
                }
            }

            // GPU visualization (Phase 3)
            if let Some(ref mut visualizer) = gpu_visualizer {
                match visualizer.render(&audio_frame) {
                    Ok(should_continue) => {
                        if !should_continue {
                            // User closed window or pressed ESC
                            break;
                        }
                    },
                    Err(e) => {
                        if config.verbose {
                            eprintln!("GPU render error: {}", e);
                        }
                        // Continue anyway, might be temporary
                    }
                }
            }

            // For non-visual mode, just print basic info periodically
            if console_visualizer.is_none() && gpu_visualizer.is_none()
                && config.verbose && frame_count % (config.target_fps * 2) == 0 {
                    println!(
                        "Frame {}: time={:.2}s, bass={:.3}, mid={:.3}, high={:.3}",
                        frame_count,
                        audio_frame.time,
                        audio_frame.bass,
                        audio_frame.mid,
                        audio_frame.high
                    );
                }

            // Track rendering performance
            if config.performance_monitor {
                let render_time = render_start.elapsed();
                performance_stats.render_times.push(render_time);

                // Keep only last 1000 samples to prevent memory growth
                if performance_stats.render_times.len() > 1000 {
                    performance_stats.render_times.remove(0);
                }
            }
        }

        frame_count += 1;
        performance_stats.total_frames += 1;

        // Track frame timing performance
        let frame_time = frame_start.elapsed();
        if config.performance_monitor {
            performance_stats.frame_times.push(frame_time);

            // Track missed frames
            if frame_time > frame_duration {
                performance_stats.missed_frames += 1;
            }

            // Keep only last 1000 samples to prevent memory growth
            if performance_stats.frame_times.len() > 1000 {
                performance_stats.frame_times.remove(0);
            }

            // Print performance stats every 5 seconds
            if frame_count % (config.target_fps * 5) == 0 {
                print_performance_stats(&performance_stats, config.target_fps);
            }
        }

        // Check for exit condition (run for different durations based on mode)
        let demo_duration = if config.gpu_mode { 60 } else if config.console_mode { 30 } else { 10 };
        if config.demo_mode && start_time.elapsed() > Duration::from_secs(demo_duration) {
            println!("Demo completed after {} seconds", demo_duration);
            break;
        }

        // Exit if audio file/folder finished playing (non-demo mode)
        if !config.demo_mode && !audio_data.is_running() {
            if config.verbose {
                println!("Audio source finished, exiting");
            }
            break;
        }

        // Maintain frame rate with adaptive timing
        if frame_time < frame_duration {
            let sleep_time = frame_duration - frame_time;
            // Use high-precision sleep for better timing accuracy
            if sleep_time > Duration::from_millis(1) {
                thread::sleep(sleep_time - Duration::from_millis(1));
                // Spin for the last millisecond for higher precision
                while frame_start.elapsed() < frame_duration {
                    std::hint::spin_loop();
                }
            } else {
                thread::sleep(sleep_time);
            }
        } else if config.verbose && frame_time > frame_duration * 2 {
            // Only warn for significant overruns to reduce spam
            println!("Significant frame overrun: {:?} (target: {:?})", frame_time, frame_duration);
        }
    }

    // Print final statistics
    let total_time = start_time.elapsed();
    let actual_fps = frame_count as f64 / total_time.as_secs_f64();

    println!("Session completed:");
    println!("  Frames rendered: {}", frame_count);
    println!("  Total time: {:.2}s", total_time.as_secs_f64());
    println!("  Average FPS: {:.1}", actual_fps);

    // Print final performance statistics if monitoring was enabled
    if config.performance_monitor {
        println!();
        println!("=== FINAL PERFORMANCE REPORT ===");
        print_performance_stats(&performance_stats, config.target_fps);

        // Performance assessment
        let performance_grade = if actual_fps >= config.target_fps as f64 * 0.95 {
            "EXCELLENT"
        } else if actual_fps >= config.target_fps as f64 * 0.85 {
            "GOOD"
        } else if actual_fps >= config.target_fps as f64 * 0.70 {
            "FAIR"
        } else {
            "NEEDS OPTIMIZATION"
        };

        println!("Performance Grade: {}", performance_grade);

        if performance_stats.missed_frames > 0 {
            println!("Recommendations:");
            println!("  - Consider reducing FFT size (--fft-size)");
            println!("  - Try lower target FPS (--fps)");
            println!("  - Use console mode for better performance");
        }
    }

    // Clean up visualizers if needed
    if let Some(ref mut visualizer) = console_visualizer {
        let _ = visualizer.cleanup();
    }
    if let Some(ref mut visualizer) = gpu_visualizer {
        visualizer.cleanup();
    }

    if config.verbose {
        println!("Main loop stopped");
    }

    Ok(())
}

fn main() {
    let result = run_application();

    if let Err(error) = result {
        graceful_shutdown(Some(error), true);
        std::process::exit(1);
    }
}

/// Main application entry point with comprehensive error handling
fn run_application() -> RetroViewResult<()> {
    let config = Config::from_args();

    // Validate configuration early
    validate_config(config.fft_size, config.sample_rate, config.target_fps)?;

    if config.verbose {
        println!("RetroView Audio Visualizer v1.0.0 starting...");
        println!("Configuration: {:?}", config);
        println!("Performance targets: 60 FPS, <50MB memory, <25% CPU");
    }

    // Create shared audio data
    let audio_data = AudioDataSharing::new(config.fft_size);

    // Start audio processing thread with error handling
    let audio_data_clone = AudioDataSharing {
        current_frame: audio_data.current_frame.clone(),
        is_running: audio_data.is_running.clone(),
    };

    let config_clone = config.clone();
    let audio_handle = thread::spawn(move || {
        if let Err(e) = audio_thread_safe(config_clone, audio_data_clone) {
            eprintln!("Audio thread error: {}", e);
        }
    });

    // Run main event loop with proper error propagation
    let main_result = main_loop(config.clone(), audio_data.clone());

    // Signal audio thread to stop
    audio_data.stop();

    // Wait for audio thread to finish with timeout
    match audio_handle.join() {
        Ok(_) => {
            if config.verbose {
                println!("Audio thread stopped cleanly");
            }
        },
        Err(_) => {
            eprintln!("Warning: Audio thread did not exit cleanly");
        }
    }

    if config.verbose {
        println!("RetroView shutdown complete");
    }

    main_result.map_err(|e| RetroViewError::GenericError(e.to_string()))
}

/// Audio thread wrapper with error handling
fn audio_thread_safe(config: Config, audio_data: AudioDataSharing) -> RetroViewResult<()> {
    audio_thread(config, audio_data);
    Ok(())
}