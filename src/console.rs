use crossterm::{
    cursor,
    event::{poll, read, Event, KeyCode},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{self, stdout, Write};
use std::time::Duration;

use crate::audio::AudioFrame;

/// Visualization modes for the console display
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VisualizationMode {
    Spectrum,  // Classic frequency spectrum bars
    Bars,      // Enhanced spectrum with audio-reactive colors
    Waveform,  // Time-domain audio waveform display
}

impl VisualizationMode {
    /// Get next mode in cycle
    pub fn next(&self) -> Self {
        match self {
            VisualizationMode::Spectrum => VisualizationMode::Bars,
            VisualizationMode::Bars => VisualizationMode::Waveform,
            VisualizationMode::Waveform => VisualizationMode::Spectrum,
        }
    }

    /// Get mode name as string
    pub fn name(&self) -> &'static str {
        match self {
            VisualizationMode::Spectrum => "Spectrum",
            VisualizationMode::Bars => "Bars",
            VisualizationMode::Waveform => "Waveform",
        }
    }
}

/// Unicode block characters for smooth bar rendering
const BLOCK_CHARS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Console visualizer using crossterm for terminal control
pub struct ConsoleVisualizer {
    width: u16,
    height: u16,
    mode: VisualizationMode,
    color_time: f32,
    is_initialized: bool,
    spectrum_bars: usize,
}

impl ConsoleVisualizer {
    /// Create new console visualizer
    pub fn new() -> io::Result<Self> {
        let (width, height) = terminal::size()?;

        Ok(Self {
            width,
            height,
            mode: VisualizationMode::Spectrum,
            color_time: 0.0,
            is_initialized: false,
            spectrum_bars: (width as usize).min(128), // Limit bars for performance
        })
    }

    /// Initialize terminal for visualization
    pub fn initialize(&mut self) -> io::Result<()> {
        if !self.is_initialized {
            // Check if we have a proper terminal before enabling raw mode
            if !atty::is(atty::Stream::Stdout) {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "No interactive terminal available"
                ));
            }

            terminal::enable_raw_mode()?;
            execute!(
                stdout(),
                terminal::Clear(ClearType::All),
                cursor::Hide
            )?;
            self.is_initialized = true;
        }
        Ok(())
    }

    /// Clean up and restore terminal
    pub fn cleanup(&mut self) -> io::Result<()> {
        if self.is_initialized {
            execute!(
                stdout(),
                ResetColor,
                terminal::Clear(ClearType::All),
                cursor::MoveTo(0, 0),
                cursor::Show
            )?;
            terminal::disable_raw_mode()?;
            self.is_initialized = false;
        }
        Ok(())
    }

    /// Render the current audio frame
    pub fn render(&mut self, audio_frame: &AudioFrame) -> io::Result<()> {
        if !self.is_initialized {
            self.initialize()?;
        }

        // Update color cycling based on audio time
        self.color_time = audio_frame.time;

        // Check for user input (non-blocking)
        if poll(Duration::from_millis(0))? {
            if let Ok(Event::Key(key_event)) = read() {
                match key_event.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        return Err(io::Error::new(io::ErrorKind::Interrupted, "User quit"));
                    }
                    KeyCode::Char('m') | KeyCode::Tab => {
                        self.mode = self.mode.next();
                    }
                    _ => {}
                }
            }
        }

        // Clear screen and move to top
        queue!(stdout(), terminal::Clear(ClearType::All), cursor::MoveTo(0, 0))?;

        // Render based on current mode
        match self.mode {
            VisualizationMode::Spectrum => self.render_spectrum(audio_frame)?,
            VisualizationMode::Bars => self.render_bars(audio_frame)?,
            VisualizationMode::Waveform => self.render_waveform(audio_frame)?,
        }

        // Show status line
        self.render_status_line(audio_frame)?;

        stdout().flush()?;
        Ok(())
    }

    /// Render spectrum visualization
    fn render_spectrum(&mut self, audio_frame: &AudioFrame) -> io::Result<()> {
        let spectrum_display_height = (self.height as usize).saturating_sub(3); // Reserve space for status
        let bar_count = self.spectrum_bars.min(audio_frame.spectrum.len());

        // Calculate which frequency bins to sample
        let bin_step = audio_frame.spectrum.len() / bar_count;

        for row in 0..spectrum_display_height {
            queue!(stdout(), cursor::MoveTo(0, row as u16))?;

            for bar_idx in 0..bar_count {
                let spectrum_idx = bar_idx * bin_step;
                let magnitude = if spectrum_idx < audio_frame.spectrum.len() {
                    audio_frame.spectrum[spectrum_idx]
                } else {
                    0.0
                };

                // Normalize magnitude to display height
                let normalized_height = (magnitude * spectrum_display_height as f32 * 2.0).min(spectrum_display_height as f32);

                // Calculate which row this bar reaches
                let bar_height_in_rows = normalized_height;
                let current_row_from_bottom = spectrum_display_height - 1 - row;

                // Determine if this position should show a block and which type
                let char_to_display = if bar_height_in_rows > current_row_from_bottom as f32 {
                    let fraction = bar_height_in_rows - current_row_from_bottom as f32;
                    let block_level = (fraction * 8.0).min(8.0) as usize;
                    BLOCK_CHARS[block_level.min(8)]
                } else {
                    ' '
                };

                // Simple color cycling - no fancy rainbow yet
                let hue = (bar_idx as f32 / bar_count as f32 * 360.0 + self.color_time * 30.0) % 360.0;
                let color = self.hsv_to_rgb_color(hue, 0.8, 0.9);

                queue!(stdout(), SetForegroundColor(color), Print(char_to_display))?;
            }
        }

        Ok(())
    }

    /// Render enhanced bars with audio-reactive colors
    fn render_bars(&mut self, audio_frame: &AudioFrame) -> io::Result<()> {
        let spectrum_display_height = (self.height as usize).saturating_sub(3);
        let bar_count = self.spectrum_bars.min(audio_frame.spectrum.len());
        let bin_step = audio_frame.spectrum.len() / bar_count;

        for row in 0..spectrum_display_height {
            queue!(stdout(), cursor::MoveTo(0, row as u16))?;

            for bar_idx in 0..bar_count {
                let spectrum_idx = bar_idx * bin_step;
                let magnitude = if spectrum_idx < audio_frame.spectrum.len() {
                    audio_frame.spectrum[spectrum_idx]
                } else {
                    0.0
                };

                // Enhanced magnitude scaling with audio reactivity
                let bass_boost = 1.0 + audio_frame.bass * 0.5;
                let mid_boost = 1.0 + audio_frame.mid * 0.3;
                let high_boost = 1.0 + audio_frame.high * 0.2;

                let boost = if bar_idx < bar_count / 3 {
                    bass_boost
                } else if bar_idx < 2 * bar_count / 3 {
                    mid_boost
                } else {
                    high_boost
                };

                let enhanced_magnitude = magnitude * boost;
                let normalized_height = (enhanced_magnitude * spectrum_display_height as f32 * 1.5).min(spectrum_display_height as f32);

                let current_row_from_bottom = spectrum_display_height - 1 - row;

                let char_to_display = if normalized_height > current_row_from_bottom as f32 {
                    let fraction = normalized_height - current_row_from_bottom as f32;
                    let block_level = (fraction * 8.0).min(8.0) as usize;
                    BLOCK_CHARS[block_level.min(8)]
                } else {
                    ' '
                };

                // Audio-reactive color cycling
                let base_hue = (bar_idx as f32 / bar_count as f32 * 360.0) % 360.0;
                let time_shift = self.color_time * 60.0; // Faster cycling
                let bass_hue_shift = audio_frame.bass * 120.0;
                let final_hue = (base_hue + time_shift + bass_hue_shift) % 360.0;

                let saturation = 0.7 + audio_frame.mid * 0.3;
                let brightness = 0.6 + enhanced_magnitude * 0.4;

                let color = self.hsv_to_rgb_color(final_hue, saturation, brightness);

                queue!(stdout(), SetForegroundColor(color), Print(char_to_display))?;
            }
        }

        Ok(())
    }

    /// Render waveform visualization (simplified for now)
    fn render_waveform(&mut self, audio_frame: &AudioFrame) -> io::Result<()> {
        let display_height = (self.height as usize).saturating_sub(3);
        let display_width = self.width as usize;

        // For waveform, we'll simulate time-domain data from spectrum
        // In a full implementation, we'd store recent time-domain samples
        queue!(stdout(), cursor::MoveTo(0, (display_height / 2) as u16))?;

        for x in 0..display_width {
            // Use spectrum data to approximate waveform
            let spectrum_idx = (x * audio_frame.spectrum.len()) / display_width;
            let amplitude = if spectrum_idx < audio_frame.spectrum.len() {
                audio_frame.spectrum[spectrum_idx]
            } else {
                0.0
            };

            // Convert amplitude to vertical position
            let center_row = display_height / 2;
            let waveform_value = (amplitude * 0.5 * display_height as f32) as usize;
            let row_offset = waveform_value.min(center_row);

            // Draw waveform line
            let row_up = center_row.saturating_sub(row_offset);
            let row_down = (center_row + row_offset).min(display_height - 1);

            // Color based on amplitude and time
            let hue = (x as f32 / display_width as f32 * 360.0 + self.color_time * 40.0) % 360.0;
            let color = self.hsv_to_rgb_color(hue, 0.9, 0.8);

            for row in row_up..=row_down {
                queue!(stdout(), cursor::MoveTo(x as u16, row as u16))?;
                queue!(stdout(), SetForegroundColor(color), Print('│'))?;
            }
        }

        Ok(())
    }

    /// Render enhanced status line with detailed audio info
    fn render_status_line(&mut self, audio_frame: &AudioFrame) -> io::Result<()> {
        let status_row = self.height.saturating_sub(3);
        queue!(stdout(), cursor::MoveTo(0, status_row))?;

        // Main status line
        let status = format!(
            "Mode: {} | Time: {:.1}s | Energy: {:.2} | Gain: {:.2}x | [M]ode [Q]uit",
            self.mode.name(),
            audio_frame.time,
            audio_frame.total_energy,
            audio_frame.dynamic_range
        );
        queue!(stdout(), SetForegroundColor(Color::White), Print(status))?;

        // Enhanced frequency band display
        let status_row2 = self.height.saturating_sub(2);
        queue!(stdout(), cursor::MoveTo(0, status_row2))?;

        let freq_status = format!(
            "Sub: {:.2} | Bass: {:.2} | Mid: {:.2} | High: {:.2} | Presence: {:.2} | Brilliance: {:.2}",
            audio_frame.sub_bass,
            audio_frame.bass,
            audio_frame.mid,
            audio_frame.high,
            audio_frame.presence,
            audio_frame.brilliance
        );
        queue!(stdout(), SetForegroundColor(Color::Cyan), Print(freq_status))?;

        Ok(())
    }

    /// Convert HSV to crossterm RGB color
    fn hsv_to_rgb_color(&self, h: f32, s: f32, v: f32) -> Color {
        let h = h % 360.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r_prime, g_prime, b_prime) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        let r = ((r_prime + m) * 255.0) as u8;
        let g = ((g_prime + m) * 255.0) as u8;
        let b = ((b_prime + m) * 255.0) as u8;

        Color::Rgb { r, g, b }
    }

    /// Get current visualization mode
    pub fn mode(&self) -> VisualizationMode {
        self.mode
    }

    /// Set visualization mode
    pub fn set_mode(&mut self, mode: VisualizationMode) {
        self.mode = mode;
    }
}

impl Drop for ConsoleVisualizer {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visualization_mode_cycle() {
        let mode = VisualizationMode::Spectrum;
        assert_eq!(mode.next(), VisualizationMode::Bars);
        assert_eq!(mode.next().next(), VisualizationMode::Waveform);
        assert_eq!(mode.next().next().next(), VisualizationMode::Spectrum);
    }

    #[test]
    fn test_visualization_mode_names() {
        assert_eq!(VisualizationMode::Spectrum.name(), "Spectrum");
        assert_eq!(VisualizationMode::Bars.name(), "Bars");
        assert_eq!(VisualizationMode::Waveform.name(), "Waveform");
    }

    #[test]
    fn test_block_chars() {
        assert_eq!(BLOCK_CHARS.len(), 9);
        assert_eq!(BLOCK_CHARS[0], ' ');
        assert_eq!(BLOCK_CHARS[8], '█');
    }
}