use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::sync::{Arc, Mutex};
use std::f32::consts::PI;

/// Enhanced frequency band structure for detailed audio analysis.
///
/// Provides a comprehensive breakdown of the audio spectrum into distinct
/// frequency ranges for more precise audio-visual mapping.
#[derive(Clone, Debug)]
struct FrequencyBands {
    bass: f32,
    mid: f32,
    high: f32,
    sub_bass: f32,
    upper_mid: f32,
    presence: f32,
    brilliance: f32,
}

/// Audio frame containing processed frequency spectrum and extracted features.
///
/// This structure represents a single frame of audio analysis, containing
/// the complete FFT spectrum as well as pre-computed frequency band values
/// for efficient real-time visualization.
///
/// # Frequency Band Mapping
///
/// - **Sub-Bass (0-60 Hz)**: Deep bass frequencies, controls zoom and glow
/// - **Bass (60-250 Hz)**: Main bass range, controls segments and scale
/// - **Mid (500-2000 Hz)**: Mid-range frequencies, controls rotation and distortion
/// - **Upper-Mid (2000-4000 Hz)**: Upper mids, controls secondary patterns
/// - **High (4000-8000 Hz)**: High frequencies, controls brightness and saturation
/// - **Presence (8000-16000 Hz)**: Presence range, controls fine details
/// - **Brilliance (16000+ Hz)**: Highest frequencies, controls sparkle and hue shifts
///
/// # Examples
///
/// ```rust
/// use retroview::audio::AudioFrame;
///
/// let frame = AudioFrame::new(1024);
/// println!("Bass level: {:.2}", frame.bass);
/// println!("Total energy: {:.2}", frame.total_energy);
/// ```
#[derive(Clone, Debug)]
pub struct AudioFrame {
    /// Complete frequency spectrum (magnitude values from FFT analysis)
    pub spectrum: Vec<f32>,
    /// Bass frequency energy (60-250 Hz range)
    pub bass: f32,
    /// Mid frequency energy (500-2000 Hz range)
    pub mid: f32,
    /// High frequency energy (4000-8000 Hz range)
    pub high: f32,
    /// Sub-bass frequency energy (0-60 Hz range)
    pub sub_bass: f32,
    /// Upper mid frequency energy (2000-4000 Hz range)
    pub upper_mid: f32,
    /// Presence frequency energy (8000-16000 Hz range)
    pub presence: f32,
    /// Brilliance frequency energy (16000+ Hz range)
    pub brilliance: f32,
    /// Total energy across all frequency bands
    pub total_energy: f32,
    /// Dynamic range factor for adaptive audio response
    pub dynamic_range: f32,
    /// Elapsed time in seconds since start
    pub time: f32,
}

impl AudioFrame {
    /// Create a new AudioFrame with specified FFT size.
    ///
    /// Initializes an empty audio frame with zero values and allocates
    /// the spectrum vector to hold FFT results.
    ///
    /// # Arguments
    ///
    /// * `fft_size` - Size of the FFT window (must be power of 2)
    ///
    /// # Returns
    ///
    /// A new `AudioFrame` instance with all fields initialized to zero.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let frame = AudioFrame::new(1024);
    /// assert_eq!(frame.spectrum.len(), 512); // FFT size / 2
    /// ```
    pub fn new(fft_size: usize) -> Self {
        Self {
            spectrum: vec![0.0; fft_size / 2],
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            sub_bass: 0.0,
            upper_mid: 0.0,
            presence: 0.0,
            brilliance: 0.0,
            total_energy: 0.0,
            dynamic_range: 1.0,
            time: 0.0,
        }
    }
}

/// Enhanced audio processor with advanced frequency analysis
pub struct MiniAudioProcessor {
    fft: Arc<dyn Fft<f32>>,
    buffer: Vec<Complex<f32>>,
    spectrum: Vec<f32>,
    window: Vec<f32>,
    fft_size: usize,
    sample_rate: f32,
    // Dynamic range tracking
    recent_peaks: Vec<f32>,
    peak_index: usize,
    auto_gain: f32,
    // Smoothing for band levels
    bass_smooth: f32,
    mid_smooth: f32,
    high_smooth: f32,
    // Enhanced frequency analysis
    frequency_bins: Vec<f32>,
}

impl MiniAudioProcessor {
    pub fn new(fft_size: usize, sample_rate: f32) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);

        // Generate Hann window for spectral leakage reduction
        let window: Vec<f32> = (0..fft_size)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (fft_size - 1) as f32).cos()))
            .collect();

        // Pre-calculate frequency bins for each FFT bin
        let frequency_bins: Vec<f32> = (0..fft_size / 2)
            .map(|i| i as f32 * sample_rate / fft_size as f32)
            .collect();

        Self {
            fft,
            buffer: vec![Complex::new(0.0, 0.0); fft_size],
            spectrum: vec![0.0; fft_size / 2],
            window,
            fft_size,
            sample_rate,
            recent_peaks: vec![0.0; 60], // Track last 60 frames (~1 second at 60fps)
            peak_index: 0,
            auto_gain: 1.0,
            bass_smooth: 0.0,
            mid_smooth: 0.0,
            high_smooth: 0.0,
            frequency_bins,
        }
    }

    /// Process audio samples and extract enhanced frequency spectrum
    pub fn process_samples(&mut self, samples: &[f32], time: f32) -> AudioFrame {
        // Ensure we have enough samples
        let sample_count = samples.len().min(self.fft_size);

        // Clear buffer
        for sample in &mut self.buffer {
            *sample = Complex::new(0.0, 0.0);
        }

        // Apply windowing and copy to complex buffer
        for (i, &sample) in samples.iter().take(sample_count).enumerate() {
            self.buffer[i] = Complex::new(sample * self.window[i], 0.0);
        }

        // Perform FFT
        self.fft.process(&mut self.buffer);

        // Calculate magnitude spectrum with improved scaling
        let fft_norm = 1.0 / (self.fft_size as f32).sqrt();
        for (i, complex) in self.buffer.iter().take(self.fft_size / 2).enumerate() {
            self.spectrum[i] = complex.norm() * fft_norm;
        }

        // Calculate total energy for dynamic range
        let total_energy: f32 = self.spectrum.iter().sum();

        // Update automatic gain control
        self.update_auto_gain(total_energy);

        // Apply auto gain to spectrum
        for magnitude in &mut self.spectrum {
            *magnitude *= self.auto_gain;
        }

        // Extract enhanced frequency band features
        let frequency_bands = self.extract_enhanced_frequency_bands();

        AudioFrame {
            spectrum: self.spectrum.clone(),
            bass: frequency_bands.bass,
            mid: frequency_bands.mid,
            high: frequency_bands.high,
            sub_bass: frequency_bands.sub_bass,
            upper_mid: frequency_bands.upper_mid,
            presence: frequency_bands.presence,
            brilliance: frequency_bands.brilliance,
            total_energy,
            dynamic_range: self.auto_gain,
            time,
        }
    }


    /// Extract enhanced frequency band averages with improved mapping
    fn extract_enhanced_frequency_bands(&mut self) -> FrequencyBands {
        let spectrum_len = self.spectrum.len();
        let _max_freq = self.sample_rate / 2.0;

        // Helper function to find bin index for frequency
        let freq_to_bin = |freq: f32| -> usize {
            ((freq * self.fft_size as f32 / self.sample_rate).round() as usize).min(spectrum_len - 1)
        };

        // Enhanced frequency band mapping (based on musical frequency ranges)
        // Sub-bass: 20-60 Hz (fundamental low frequencies)
        let sub_bass = self.extract_weighted_band(0, freq_to_bin(60.0));

        // Bass: 60-250 Hz (bass instruments, kick drums)
        let bass_raw = self.extract_weighted_band(freq_to_bin(60.0), freq_to_bin(250.0));

        // Mid: 250-2000 Hz (vocals, most instruments)
        let mid_raw = self.extract_weighted_band(freq_to_bin(250.0), freq_to_bin(2000.0));

        // Upper mid: 2-6 kHz (vocal presence, instrument definition)
        let upper_mid = self.extract_weighted_band(freq_to_bin(2000.0), freq_to_bin(6000.0));

        // Presence: 6-12 kHz (clarity, definition)
        let presence = self.extract_weighted_band(freq_to_bin(6000.0), freq_to_bin(12000.0));

        // High/Brilliance: 12+ kHz (air, sparkle)
        let high_raw = self.extract_weighted_band(freq_to_bin(12000.0), spectrum_len);
        let brilliance = high_raw;

        // Apply exponential smoothing to reduce jitter
        let smoothing_factor = 0.7; // Adjust for responsiveness vs smoothness
        self.bass_smooth = self.bass_smooth * smoothing_factor + bass_raw * (1.0 - smoothing_factor);
        self.mid_smooth = self.mid_smooth * smoothing_factor + mid_raw * (1.0 - smoothing_factor);
        self.high_smooth = self.high_smooth * smoothing_factor + high_raw * (1.0 - smoothing_factor);

        FrequencyBands {
            bass: self.bass_smooth,
            mid: self.mid_smooth,
            high: self.high_smooth,
            sub_bass,
            upper_mid,
            presence,
            brilliance,
        }
    }

    /// Extract weighted average from frequency band with perceptual weighting
    fn extract_weighted_band(&self, start_bin: usize, end_bin: usize) -> f32 {
        if start_bin >= end_bin || start_bin >= self.spectrum.len() {
            return 0.0;
        }

        let end_bin = end_bin.min(self.spectrum.len());
        let range = end_bin - start_bin;

        if range == 0 {
            return 0.0;
        }

        // Perceptual weighting: emphasize lower frequencies in each band
        let mut weighted_sum = 0.0;
        let mut weight_sum = 0.0;

        for (i, &magnitude) in self.spectrum[start_bin..end_bin].iter().enumerate() {
            // Apply logarithmic weighting to emphasize lower frequencies
            let weight = 1.0 / (1.0 + (i as f32 / range as f32) * 2.0);
            weighted_sum += magnitude * weight;
            weight_sum += weight;
        }

        if weight_sum > 0.0 {
            weighted_sum / weight_sum
        } else {
            0.0
        }
    }

    /// Update automatic gain control based on recent peak levels
    fn update_auto_gain(&mut self, current_energy: f32) {
        // Store current peak in circular buffer
        self.recent_peaks[self.peak_index] = current_energy;
        self.peak_index = (self.peak_index + 1) % self.recent_peaks.len();

        // Calculate average peak level over recent frames
        let avg_peak = self.recent_peaks.iter().sum::<f32>() / self.recent_peaks.len() as f32;

        // Target level for normalization (adjust based on desired sensitivity)
        let target_level = 0.3;

        if avg_peak > 0.0 {
            let desired_gain = target_level / avg_peak;
            // Smooth gain changes to prevent sudden jumps
            let gain_smoothing = 0.95;
            self.auto_gain = self.auto_gain * gain_smoothing + desired_gain * (1.0 - gain_smoothing);
            // Clamp gain to reasonable range
            self.auto_gain = self.auto_gain.clamp(0.1, 10.0);
        }
    }

    pub fn fft_size(&self) -> usize {
        self.fft_size
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }
}

/// Thread-safe audio data sharing
#[derive(Clone)]
pub struct AudioDataSharing {
    pub current_frame: Arc<Mutex<AudioFrame>>,
    pub is_running: Arc<Mutex<bool>>,
}

impl AudioDataSharing {
    pub fn new(fft_size: usize) -> Self {
        Self {
            current_frame: Arc::new(Mutex::new(AudioFrame::new(fft_size))),
            is_running: Arc::new(Mutex::new(true)),
        }
    }

    pub fn update_frame(&self, frame: AudioFrame) {
        if let Ok(mut current) = self.current_frame.try_lock() {
            *current = frame;
        }
    }

    pub fn get_frame(&self) -> Option<AudioFrame> {
        self.current_frame.try_lock().ok().map(|frame| frame.clone())
    }

    pub fn stop(&self) {
        if let Ok(mut running) = self.is_running.lock() {
            *running = false;
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running.lock().map(|r| *r).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_processor_creation() {
        let processor = MiniAudioProcessor::new(1024, 44100.0);
        assert_eq!(processor.fft_size(), 1024);
        assert_eq!(processor.sample_rate(), 44100.0);
    }

    #[test]
    fn test_audio_frame_creation() {
        let frame = AudioFrame::new(1024);
        assert_eq!(frame.spectrum.len(), 512); // FFT/2
        assert_eq!(frame.bass, 0.0);
        assert_eq!(frame.mid, 0.0);
        assert_eq!(frame.high, 0.0);
        assert_eq!(frame.sub_bass, 0.0);
        assert_eq!(frame.upper_mid, 0.0);
        assert_eq!(frame.presence, 0.0);
        assert_eq!(frame.brilliance, 0.0);
        assert_eq!(frame.total_energy, 0.0);
        assert_eq!(frame.dynamic_range, 1.0);
    }

    #[test]
    fn test_audio_data_sharing() {
        let sharing = AudioDataSharing::new(1024);
        assert!(sharing.is_running());

        let frame = AudioFrame::new(1024);
        sharing.update_frame(frame);

        let retrieved = sharing.get_frame();
        assert!(retrieved.is_some());

        sharing.stop();
        assert!(!sharing.is_running());
    }
}