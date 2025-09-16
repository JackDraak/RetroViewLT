// Simple test to verify console visualizer modes in an interactive environment
use std::time::{Duration, Instant};
use std::thread;

mod audio;
mod console;
mod demo;

use audio::{AudioFrame, MiniAudioProcessor};
use console::{ConsoleVisualizer, VisualizationMode};
use demo::DemoAudioSource;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("RetroView Console Visualizer Test");
    println!("This test requires an interactive terminal");
    println!("Press Ctrl+C to exit");
    println!();

    // Initialize audio components
    let mut processor = MiniAudioProcessor::new(1024, 44100.0);
    let mut demo_source = DemoAudioSource::new(44100.0, 512);

    // Initialize console visualizer
    let mut visualizer = ConsoleVisualizer::new()?;

    // Test different modes
    let modes = [
        VisualizationMode::Spectrum,
        VisualizationMode::Bars,
        VisualizationMode::Waveform,
    ];

    for (mode_idx, &mode) in modes.iter().enumerate() {
        println!("Testing mode: {}", mode.name());
        visualizer.set_mode(mode);

        let start_time = Instant::now();
        while start_time.elapsed() < Duration::from_secs(3) {
            // Generate demo audio
            let samples = demo_source.next_buffer();
            let audio_frame = processor.process_samples(&samples, demo_source.get_time());

            // Render
            match visualizer.render(&audio_frame) {
                Ok(_) => {},
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::Interrupted {
                        return Ok(());
                    } else {
                        eprintln!("Render error: {}", e);
                        return Err(e.into());
                    }
                }
            }

            thread::sleep(Duration::from_millis(16)); // ~60 FPS
        }

        if mode_idx < modes.len() - 1 {
            println!("Switching to next mode in 1 second...");
            thread::sleep(Duration::from_secs(1));
        }
    }

    println!("Test completed successfully!");
    Ok(())
}