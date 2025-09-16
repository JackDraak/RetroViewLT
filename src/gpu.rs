use crate::audio::AudioFrame;
use glam::Vec2;
use minifb::{Key, Window, WindowOptions};
use std::f32::consts::PI;

/// Resolution constants for GPU rendering
const WIDTH: usize = 800;
const HEIGHT: usize = 600;

/// Visual effect modes
#[derive(Debug, Clone, Copy)]
pub enum EffectMode {
    Kaleidoscope,
    Tunnel,
    Plasma,
}

/// GPU visualizer using minifb for pixel buffer rendering
pub struct GpuVisualizer {
    window: Window,
    buffer: Vec<u32>,
    time: f32,
    effect_mode: EffectMode,
    mode_switch_time: f32,
    // Parameter smoothing for better visual flow
    smooth_bass: f32,
    smooth_mid: f32,
    smooth_high: f32,
    smooth_sub_bass: f32,
    smooth_presence: f32,
    // Visual parameter state
    current_zoom: f32,
    current_rotation_speed: f32,
    current_segments: f32,
    current_hue_shift: f32,
    // Interactive controls
    audio_sensitivity: f32,
    bass_response: f32,
    mid_response: f32,
    high_response: f32,
    color_speed: f32,
}

impl GpuVisualizer {
    /// Create a new GPU visualizer with 800x600 window
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut window = Window::new(
            "RetroView - GPU Kaleidoscope Visualizer",
            WIDTH,
            HEIGHT,
            WindowOptions::default(),
        )?;

        // Limit to max ~60 FPS update rate
        window.set_target_fps(60);

        let buffer = vec![0; WIDTH * HEIGHT];

        Ok(Self {
            window,
            buffer,
            time: 0.0,
            effect_mode: EffectMode::Kaleidoscope,
            mode_switch_time: 0.0,
            // Initialize smoothing parameters
            smooth_bass: 0.0,
            smooth_mid: 0.0,
            smooth_high: 0.0,
            smooth_sub_bass: 0.0,
            smooth_presence: 0.0,
            // Initialize visual parameters
            current_zoom: 0.3,
            current_rotation_speed: 0.5,
            current_segments: 6.0,
            current_hue_shift: 0.0,
            // Initialize interactive controls
            audio_sensitivity: 1.0,
            bass_response: 1.0,
            mid_response: 1.0,
            high_response: 1.0,
            color_speed: 1.0,
        })
    }

    /// Render a frame with enhanced audio-reactive visuals
    pub fn render(&mut self, audio_frame: &AudioFrame) -> Result<bool, Box<dyn std::error::Error>> {
        // Update time
        self.time = audio_frame.time;

        // Handle interactive controls
        self.handle_interactive_controls();

        // Update smoothed audio parameters with temporal interpolation
        self.update_smooth_parameters(audio_frame);

        // Switch effects periodically (every 15 seconds for longer viewing)
        if self.time - self.mode_switch_time > 15.0 {
            self.effect_mode = match self.effect_mode {
                EffectMode::Kaleidoscope => EffectMode::Tunnel,
                EffectMode::Tunnel => EffectMode::Plasma,
                EffectMode::Plasma => EffectMode::Kaleidoscope,
            };
            self.mode_switch_time = self.time;
        }

        // Optimized buffer clearing - use unsafe for maximum performance
        unsafe {
            std::ptr::write_bytes(self.buffer.as_mut_ptr(), 0, self.buffer.len());
        }

        // Render the current effect with enhanced parameters
        match self.effect_mode {
            EffectMode::Kaleidoscope => self.render_enhanced_kaleidoscope(audio_frame),
            EffectMode::Tunnel => self.render_enhanced_tunnel(audio_frame),
            EffectMode::Plasma => self.render_enhanced_plasma(audio_frame),
        }

        // Display help overlay periodically
        if self.window.is_key_down(Key::H) || self.time as i32 % 30 == 0 {
            self.render_help_overlay();
        }

        // Update window
        self.window.update_with_buffer(&self.buffer, WIDTH, HEIGHT)?;

        // Check for window close or ESC key
        Ok(self.window.is_open() && !self.window.is_key_down(Key::Escape))
    }

    /// Handle interactive controls for real-time parameter adjustment
    fn handle_interactive_controls(&mut self) {
        // Keyboard controls for real-time parameter adjustment
        if self.window.is_key_down(Key::Key1) {
            self.audio_sensitivity = (self.audio_sensitivity * 1.02).min(3.0);
        }
        if self.window.is_key_down(Key::Key2) {
            self.audio_sensitivity = (self.audio_sensitivity * 0.98).max(0.1);
        }
        if self.window.is_key_down(Key::Key3) {
            self.bass_response = (self.bass_response * 1.02).min(3.0);
        }
        if self.window.is_key_down(Key::Key4) {
            self.bass_response = (self.bass_response * 0.98).max(0.1);
        }
        if self.window.is_key_down(Key::Key5) {
            self.mid_response = (self.mid_response * 1.02).min(3.0);
        }
        if self.window.is_key_down(Key::Key6) {
            self.mid_response = (self.mid_response * 0.98).max(0.1);
        }
        if self.window.is_key_down(Key::Key7) {
            self.high_response = (self.high_response * 1.02).min(3.0);
        }
        if self.window.is_key_down(Key::Key8) {
            self.high_response = (self.high_response * 0.98).max(0.1);
        }
        if self.window.is_key_down(Key::Key9) {
            self.color_speed = (self.color_speed * 1.02).min(3.0);
        }
        if self.window.is_key_down(Key::Key0) {
            self.color_speed = (self.color_speed * 0.98).max(0.1);
        }
        if self.window.is_key_down(Key::R) {
            // Reset to defaults
            self.audio_sensitivity = 1.0;
            self.bass_response = 1.0;
            self.mid_response = 1.0;
            self.high_response = 1.0;
            self.color_speed = 1.0;
        }
        if self.window.is_key_down(Key::Space) {
            // Cycle effect mode manually
            self.effect_mode = match self.effect_mode {
                EffectMode::Kaleidoscope => EffectMode::Tunnel,
                EffectMode::Tunnel => EffectMode::Plasma,
                EffectMode::Plasma => EffectMode::Kaleidoscope,
            };
            self.mode_switch_time = self.time; // Reset timer
        }
    }

    /// Update smoothed parameters with temporal interpolation
    fn update_smooth_parameters(&mut self, audio_frame: &AudioFrame) {
        // Adaptive smoothing factor based on dynamic range
        let base_smoothing = 0.85;
        let dynamic_smoothing = base_smoothing + (1.0 - audio_frame.dynamic_range) * 0.1;
        let smoothing = dynamic_smoothing.clamp(0.7, 0.95);

        // Apply smoothing to audio parameters
        self.smooth_bass = self.smooth_bass * smoothing + audio_frame.bass * self.bass_response * self.audio_sensitivity * (1.0 - smoothing);
        self.smooth_mid = self.smooth_mid * smoothing + audio_frame.mid * self.mid_response * self.audio_sensitivity * (1.0 - smoothing);
        self.smooth_high = self.smooth_high * smoothing + audio_frame.high * self.high_response * self.audio_sensitivity * (1.0 - smoothing);
        self.smooth_sub_bass = self.smooth_sub_bass * smoothing + audio_frame.sub_bass * self.audio_sensitivity * (1.0 - smoothing);
        self.smooth_presence = self.smooth_presence * smoothing + audio_frame.presence * self.audio_sensitivity * (1.0 - smoothing);

        // Update visual parameters with smooth interpolation
        let target_zoom = 0.2 + self.smooth_bass.clamp(0.0, 1.0) * 0.6 + self.smooth_sub_bass.clamp(0.0, 1.0) * 0.3;
        let target_rotation_speed = 0.3 + self.smooth_mid.clamp(0.0, 1.0) * 2.5;
        let target_segments = 4.0 + self.smooth_bass.clamp(0.0, 1.0) * 12.0;
        let target_hue_shift = self.time * 0.15 * self.color_speed + self.smooth_high.clamp(0.0, 1.0) * 2.0;

        // Smooth visual parameter transitions
        let visual_smoothing = 0.92;
        self.current_zoom = self.current_zoom * visual_smoothing + target_zoom * (1.0 - visual_smoothing);
        self.current_rotation_speed = self.current_rotation_speed * visual_smoothing + target_rotation_speed * (1.0 - visual_smoothing);
        self.current_segments = self.current_segments * visual_smoothing + target_segments * (1.0 - visual_smoothing);
        self.current_hue_shift = target_hue_shift; // No smoothing for hue to maintain color flow
    }

    /// Render enhanced kaleidoscope effect with improved audio mapping and maximum optimization
    fn render_enhanced_kaleidoscope(&mut self, audio_frame: &AudioFrame) {
        // Use smoothed audio parameters for stable visual response
        let bass_intensity = self.smooth_bass.clamp(0.0, 1.0);
        let mid_intensity = self.smooth_mid.clamp(0.0, 1.0);
        let high_intensity = self.smooth_high.clamp(0.0, 1.0);
        let sub_bass_intensity = self.smooth_sub_bass.clamp(0.0, 1.0);
        let presence_intensity = self.smooth_presence.clamp(0.0, 1.0);

        // Use smoothed visual parameters
        let zoom = self.current_zoom;
        let rotation_speed = self.current_rotation_speed;
        let segments = self.current_segments.round() as i32;
        let hue_shift = self.current_hue_shift;
        let pattern_freq = 4.0 + mid_intensity * 8.0 + presence_intensity * 4.0;

        // Pre-compute rotation values
        let rotation_angle = self.time * rotation_speed;
        let cos_rot = rotation_angle.cos();
        let sin_rot = rotation_angle.sin();

        // Pre-compute time-based values
        let pattern_time = self.time;
        let pattern_time2 = self.time * 0.7;
        let presence_time = self.time * 3.0;

        // Pre-compute center offset values
        let center_offset_x = (self.time * 0.3).sin() * 0.1;
        let center_offset_y = (self.time * 0.4).cos() * 0.1;

        // Pre-compute constants for coordinate transformation
        let aspect_ratio = WIDTH as f32 / HEIGHT as f32;
        let inv_width = 1.0 / WIDTH as f32;
        let inv_height = 1.0 / HEIGHT as f32;
        let inv_zoom = 1.0 / zoom;
        let dynamic_segments = segments.max(3) as f32;
        let slice_angle = 2.0 * PI / dynamic_segments;
        let half_slice = slice_angle * 0.5;
        let inv_slice_angle = 1.0 / slice_angle;

        // Pre-compute audio-related values
        let bass_sub_glow = bass_intensity * 0.7 + sub_bass_intensity * 0.5;
        let high_sat_boost = high_intensity * 0.3;
        let presence_sat_boost = presence_intensity * 0.15;
        let high_val_boost = high_intensity * 0.4;
        let presence_val_boost = presence_intensity * 0.2;
        let brilliance_hue = audio_frame.brilliance * 0.1;
        let presence_pattern_freq = presence_intensity * 0.3;
        let presence_pattern_base = pattern_freq * 15.0;

        // Critical optimization: Process in chunks to improve cache locality
        const CHUNK_SIZE: usize = 64;
        for y_chunk in (0..HEIGHT).step_by(CHUNK_SIZE) {
            let y_end = (y_chunk + CHUNK_SIZE).min(HEIGHT);

            for y in y_chunk..y_end {
                let fy = (y as f32 * inv_height - 0.5) * 2.0;
                let fy_plus_offset = fy + center_offset_y;
                let pixel_base = y * WIDTH;

                for x in 0..WIDTH {
                    let fx = (x as f32 * inv_width - 0.5) * 2.0 * aspect_ratio;
                    let fx_plus_offset = fx + center_offset_x;

                    // Apply zoom transformation (optimized)
                    let scaled_x = fx_plus_offset * inv_zoom;
                    let scaled_y = fy_plus_offset * inv_zoom;

                    // Apply rotation (inlined for maximum performance)
                    let rotated_x = scaled_x * cos_rot - scaled_y * sin_rot;
                    let rotated_y = scaled_x * sin_rot + scaled_y * cos_rot;

                    // Kaleidoscope mathematics (heavily optimized)
                    let radius_sq = rotated_x * rotated_x + rotated_y * rotated_y;
                    let radius = radius_sq.sqrt();
                    let angle = rotated_y.atan2(rotated_x);

                    // Optimized angle folding
                    let folded_angle = ((angle % slice_angle) - half_slice).abs();
                    let pattern_x = folded_angle * inv_slice_angle;

                    // Fast pattern generation with fewer sine/cosine calls
                    let pattern_arg1 = pattern_x * pattern_freq + pattern_time;
                    let pattern_arg2 = radius * pattern_freq + pattern_time2;
                    let pattern_value = pattern_arg1.sin() * pattern_arg2.cos();

                    // Optimized center glow calculation
                    let center_glow = 1.0 / (radius * 1.5 + 0.05);
                    let glow_intensity = bass_sub_glow * center_glow;

                    // Optimized presence pattern (reduce sine calls)
                    let presence_pattern = if presence_pattern_freq > 0.01 {
                        (pattern_x * presence_pattern_base + presence_time).sin() * presence_pattern_freq
                    } else {
                        0.0
                    };

                    let combined_pattern = pattern_value + presence_pattern;

                    // Optimized intensity calculation
                    let base_intensity = (combined_pattern + 1.0) * 0.5;
                    let total_intensity = (base_intensity + glow_intensity).clamp(0.0, 1.0);

                    // Optimized HSV color calculation
                    let hue = (hue_shift + pattern_x * 0.4 + radius * 0.2 + brilliance_hue) % 1.0;
                    let saturation = 0.6 + high_sat_boost + presence_sat_boost;
                    let value = total_intensity * (0.4 + high_val_boost + presence_val_boost);

                    // Inline HSV to RGB for maximum performance
                    let color = fast_hsv_to_rgb(hue, saturation, value);
                    self.buffer[pixel_base + x] = color;
                }
            }
        }
    }

    /// Render enhanced tunnel effect with maximum optimization
    fn render_enhanced_tunnel(&mut self, audio_frame: &AudioFrame) {
        // Use smoothed audio parameters
        let bass_intensity = self.smooth_bass.clamp(0.0, 1.0);
        let mid_intensity = self.smooth_mid.clamp(0.0, 1.0);
        let high_intensity = self.smooth_high.clamp(0.0, 1.0);
        let sub_bass_intensity = self.smooth_sub_bass.clamp(0.0, 1.0);

        // Pre-compute time-dependent values
        let tunnel_speed = 0.8 + bass_intensity * 2.5 + sub_bass_intensity * 1.5;
        let tunnel_twist = mid_intensity * 1.8 + audio_frame.upper_mid * 0.8;
        let hue_shift = self.current_hue_shift;
        let time_tunnel = self.time * tunnel_speed;

        // Pre-compute constants
        let aspect_ratio = WIDTH as f32 / HEIGHT as f32;
        let inv_width = 1.0 / WIDTH as f32;
        let inv_height = 1.0 / HEIGHT as f32;
        let inv_two_pi = 1.0 / (2.0 * PI);
        let tunnel_pattern_freq = 10.0;
        let twist_freq = 8.0;
        let saturation_base = 0.8 + high_intensity * 0.2;
        let value_base = 0.6 + bass_intensity * 0.4;

        // Process in chunks for better cache performance
        const CHUNK_SIZE: usize = 32;
        for y_chunk in (0..HEIGHT).step_by(CHUNK_SIZE) {
            let y_end = (y_chunk + CHUNK_SIZE).min(HEIGHT);

            for y in y_chunk..y_end {
                let fy = (y as f32 * inv_height - 0.5) * 2.0;
                let fy_sq = fy * fy;
                let pixel_base = y * WIDTH;

                for x in 0..WIDTH {
                    let fx = (x as f32 * inv_width - 0.5) * 2.0 * aspect_ratio;
                    let fx_sq = fx * fx;

                    // Optimized radius calculation
                    let radius_sq = fx_sq + fy_sq;
                    let radius = radius_sq.sqrt();
                    let angle = fy.atan2(fx);

                    // Tunnel transformation: 1/(radius + 0.1)
                    let tunnel_depth = 1.0 / (radius + 0.1);
                    let tunnel_coord = tunnel_depth + time_tunnel;

                    // Add twist based on audio
                    let twisted_angle = angle + tunnel_coord * tunnel_twist;

                    // Optimized pattern calculation
                    let pattern_arg1 = tunnel_coord * tunnel_pattern_freq;
                    let pattern_arg2 = twisted_angle * twist_freq;
                    let pattern = pattern_arg1.sin() * pattern_arg2.cos();
                    let intensity = ((pattern + 1.0) * 0.5 * tunnel_depth * 2.0).clamp(0.0, 1.0);

                    // Optimized color calculation
                    let hue = (hue_shift + tunnel_coord * 0.2 + twisted_angle * inv_two_pi) % 1.0;
                    let value = intensity * value_base;

                    let color = fast_hsv_to_rgb(hue, saturation_base, value);
                    self.buffer[pixel_base + x] = color;
                }
            }
        }
    }

    /// Render enhanced plasma effect with multiple sine waves and maximum optimization
    fn render_enhanced_plasma(&mut self, _audio_frame: &AudioFrame) {
        // Use smoothed audio parameters
        let bass_intensity = self.smooth_bass.clamp(0.0, 1.0);
        let mid_intensity = self.smooth_mid.clamp(0.0, 1.0);
        let high_intensity = self.smooth_high.clamp(0.0, 1.0);
        let presence_intensity = self.smooth_presence.clamp(0.0, 1.0);

        // Pre-compute all time-dependent values
        let time_scale = 0.8 + mid_intensity * 1.8 + presence_intensity * 0.7;
        let frequency_scale = 2.5 + bass_intensity * 4.0 + self.smooth_sub_bass * 2.0;
        let hue_speed = self.color_speed;

        let time1 = self.time * time_scale;
        let time2 = time1 * 0.7;
        let time3 = time1 * 1.3;
        let time4 = time1 * 0.9;
        let hue_time = self.time * hue_speed;

        // Pre-compute all scaling values
        let freq_half = frequency_scale * 0.5;
        let freq_08 = frequency_scale * 0.8;
        let inv_width = 1.0 / WIDTH as f32;
        let inv_height = 1.0 / HEIGHT as f32;
        let saturation_base = 0.9 + high_intensity * 0.1;
        let value_multiplier = 0.7 + bass_intensity * 0.3;
        let hue_spatial_x = 0.1;
        let hue_spatial_y = 0.1;
        let hue_plasma_factor = 0.3;

        // Process in chunks for optimal cache usage
        const CHUNK_SIZE: usize = 32;
        for y_chunk in (0..HEIGHT).step_by(CHUNK_SIZE) {
            let y_end = (y_chunk + CHUNK_SIZE).min(HEIGHT);

            for y in y_chunk..y_end {
                let fy = y as f32 * inv_height;
                let pixel_base = y * WIDTH;

                // Pre-compute y-dependent values
                let fy_freq = fy * frequency_scale;
                let fy_half = fy * freq_half;
                let fy_08 = fy * freq_08;
                let hue_y_component = fy * hue_spatial_y;

                for x in 0..WIDTH {
                    let fx = x as f32 * inv_width;

                    // Pre-compute x-dependent values
                    let fx_freq = fx * frequency_scale;
                    let fx_half = fx * freq_half;
                    let fx_08 = fx * freq_08;

                    // Optimized sine wave calculations with reduced function calls
                    let plasma1 = (fx_freq + time1).sin();
                    let plasma2 = (fy_freq + time2).sin();
                    let plasma3 = ((fx_half + fy_half) + time3).sin();
                    let plasma4 = ((fx_08 - fy_08) + time4).cos();

                    // Combine waves with optimized arithmetic
                    let plasma_value = (plasma1 + plasma2 + plasma3 + plasma4) * 0.25;
                    let intensity = ((plasma_value + 1.0) * 0.5).clamp(0.0, 1.0);

                    // Optimized hue calculation
                    let hue_base = hue_time + plasma_value * hue_plasma_factor;
                    let hue_spatial = fx * hue_spatial_x + hue_y_component;
                    let hue = (hue_base + hue_spatial) % 1.0;

                    let value = intensity * value_multiplier;

                    let color = fast_hsv_to_rgb(hue, saturation_base, value);
                    self.buffer[pixel_base + x] = color;
                }
            }
        }
    }

    /// Display help overlay with current parameter values
    fn render_help_overlay(&mut self) {
        // This would ideally overlay text on the visualization
        // For now, we'll use the window title to show current parameters
        let title = format!(
            "RetroView - Mode: {:?} | Sens: {:.1} | Bass: {:.1} | Mid: {:.1} | High: {:.1} | Color: {:.1}",
            self.effect_mode, self.audio_sensitivity, self.bass_response, self.mid_response, self.high_response, self.color_speed
        );

        // minifb doesn't support window title updates during runtime easily,
        // so we'll print to console for now
        if self.time as i32 % 5 == 0 { // Print every 5 seconds
            println!("Controls: 1/2=Sensitivity, 3/4=Bass, 5/6=Mid, 7/8=High, 9/0=Color, R=Reset, Space=Mode");
            println!("{}", title);
        }
    }

    pub fn cleanup(&mut self) {
        // Window cleanup happens automatically when dropped
    }
}

/// Optimized fast HSV to RGB conversion with minimal branching
#[inline(always)]
fn fast_hsv_to_rgb(h: f32, s: f32, v: f32) -> u32 {
    let h = h.fract(); // Ensure hue is in [0, 1]
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let h6 = h * 6.0;
    let sector = h6 as i32;
    let f = h6 - sector as f32;

    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    let (r, g, b) = match sector {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    // Fast float to int conversion
    let r_int = (r * 255.0) as u32;
    let g_int = (g * 255.0) as u32;
    let b_int = (b * 255.0) as u32;

    // Pack RGB into u32 with bit operations
    0xFF000000 | (r_int << 16) | (g_int << 8) | b_int
}

/// Convert HSV color to RGB and pack into u32 (kept for compatibility)
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> u32 {
    fast_hsv_to_rgb(h, s, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hsv_to_rgb() {
        // Test pure red
        let red = hsv_to_rgb(0.0, 1.0, 1.0);
        assert_eq!(red & 0xFF0000, 0xFF0000); // Red component should be max

        // Test pure green
        let green = hsv_to_rgb(1.0/3.0, 1.0, 1.0);
        assert_eq!((green & 0x00FF00) >> 8, 0xFF); // Green component should be max

        // Test pure blue
        let blue = hsv_to_rgb(2.0/3.0, 1.0, 1.0);
        assert_eq!(blue & 0x0000FF, 0xFF); // Blue component should be max

        // Test white (no saturation)
        let white = hsv_to_rgb(0.0, 0.0, 1.0);
        assert_eq!(white, 0xFFFFFFFF);

        // Test black (no value)
        let black = hsv_to_rgb(0.0, 1.0, 0.0);
        assert_eq!(black, 0xFF000000);
    }
}