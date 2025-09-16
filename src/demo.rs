use std::f32::consts::PI;

/// Demo audio generator for testing without hardware dependencies
pub struct DemoAudioGenerator {
    sample_rate: f32,
    frame_count: u64,
    time: f32,
}

impl DemoAudioGenerator {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            frame_count: 0,
            time: 0.0,
        }
    }

    /// Generate demo audio samples simulating bass + harmonics
    pub fn generate_samples(&mut self, buffer_size: usize) -> Vec<f32> {
        let mut samples = Vec::with_capacity(buffer_size);

        for i in 0..buffer_size {
            let sample_time = self.time + (i as f32 / self.sample_rate);
            let sample = self.generate_sample(sample_time);
            samples.push(sample);
        }

        // Update time and frame count
        self.time += buffer_size as f32 / self.sample_rate;
        self.frame_count += 1;

        samples
    }

    /// Generate a single audio sample with procedural content
    fn generate_sample(&self, time: f32) -> f32 {
        // Base frequencies for different musical elements
        let bass_freq = 60.0 + 20.0 * (time * 0.5).sin(); // Oscillating bass 40-80 Hz
        let kick_freq = 80.0;
        let mid_freq = 440.0; // A4 note
        let high_freq = 1760.0; // High A

        // Rhythmic patterns
        let beat_period = 0.5; // 120 BPM
        let beat_phase = (time / beat_period) % 1.0;
        let kick_envelope = if beat_phase < 0.1 { 1.0 - beat_phase * 10.0 } else { 0.0 };

        // Bass component with harmonics
        let bass = bass_freq * 2.0 * PI * time;
        let bass_fundamental = (bass).sin() * 0.3;
        let bass_harmonic2 = (bass * 2.0).sin() * 0.15;
        let bass_harmonic3 = (bass * 3.0).sin() * 0.1;
        let bass_total = (bass_fundamental + bass_harmonic2 + bass_harmonic3) * (0.8 + 0.2 * (time * 0.3).sin());

        // Kick drum simulation
        let kick = (kick_freq * 2.0 * PI * time).sin() * kick_envelope * 0.4;

        // Mid-frequency content (melody simulation)
        let melody_time = time * 0.25; // Slower melody
        let melody_note = ((melody_time * 4.0) as i32 % 8) as f32; // 8-note pattern
        let melody_freq = mid_freq * (1.0 + melody_note * 0.1); // Simple scale
        let melody = (melody_freq * 2.0 * PI * time).sin() * 0.2 * (time * 2.0).sin().abs();

        // High frequency sparkle
        let sparkle_envelope = ((time * 8.0).sin() * 0.5 + 0.5).powi(3);
        let sparkle = (high_freq * 2.0 * PI * time).sin() * sparkle_envelope * 0.1;

        // Noise component for texture
        let noise = (time * 12345.67).sin() * (time * 23456.78).cos() * 0.02;

        // Combine all components
        let total = bass_total + kick + melody + sparkle + noise;

        // Apply gentle compression to prevent clipping
        total.tanh() * 0.7
    }

    /// Get current time in seconds
    pub fn get_time(&self) -> f32 {
        self.time
    }

    /// Get frame count
    pub fn get_frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Reset generator to beginning
    pub fn reset(&mut self) {
        self.time = 0.0;
        self.frame_count = 0;
    }
}

/// Demo audio source that continuously generates procedural audio
pub struct DemoAudioSource {
    generator: DemoAudioGenerator,
    buffer_size: usize,
}

impl DemoAudioSource {
    pub fn new(sample_rate: f32, buffer_size: usize) -> Self {
        Self {
            generator: DemoAudioGenerator::new(sample_rate),
            buffer_size,
        }
    }

    /// Get next audio buffer
    pub fn next_buffer(&mut self) -> Vec<f32> {
        self.generator.generate_samples(self.buffer_size)
    }

    /// Get current time
    pub fn get_time(&self) -> f32 {
        self.generator.get_time()
    }

    /// Get buffer size
    pub fn buffer_size(&self) -> usize {
        self.buffer_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_generator_creation() {
        let generator = DemoAudioGenerator::new(44100.0);
        assert_eq!(generator.get_time(), 0.0);
        assert_eq!(generator.get_frame_count(), 0);
    }

    #[test]
    fn test_demo_sample_generation() {
        let mut generator = DemoAudioGenerator::new(44100.0);
        let samples = generator.generate_samples(1024);

        assert_eq!(samples.len(), 1024);

        // Check that samples are in reasonable range (-1.0 to 1.0)
        for sample in &samples {
            assert!(sample.abs() <= 1.0, "Sample out of range: {}", sample);
        }

        // Check that time advanced
        assert!(generator.get_time() > 0.0);
        assert_eq!(generator.get_frame_count(), 1);
    }

    #[test]
    fn test_demo_audio_source() {
        let mut source = DemoAudioSource::new(44100.0, 512);
        assert_eq!(source.buffer_size(), 512);

        let buffer1 = source.next_buffer();
        let buffer2 = source.next_buffer();

        assert_eq!(buffer1.len(), 512);
        assert_eq!(buffer2.len(), 512);

        // Buffers should be different (time progresses)
        assert_ne!(buffer1, buffer2);
    }

    #[test]
    fn test_generator_reset() {
        let mut generator = DemoAudioGenerator::new(44100.0);

        // Generate some samples to advance time
        generator.generate_samples(1024);
        assert!(generator.get_time() > 0.0);
        assert!(generator.get_frame_count() > 0);

        // Reset should bring everything back to zero
        generator.reset();
        assert_eq!(generator.get_time(), 0.0);
        assert_eq!(generator.get_frame_count(), 0);
    }
}