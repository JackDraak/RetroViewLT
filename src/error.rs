/// Comprehensive error handling for RetroView Audio Visualizer
use std::fmt;

/// Main error type for RetroView operations
#[derive(Debug)]
pub enum RetroViewError {
    /// Audio processing related errors
    AudioError(String),
    /// Graphics/rendering related errors
    GraphicsError(String),
    /// Configuration or CLI argument errors
    ConfigError(String),
    /// FFT processing errors
    FftError(String),
    /// Window/UI related errors
    WindowError(String),
    /// Thread communication errors
    ThreadError(String),
    /// I/O related errors
    IoError(std::io::Error),
    /// Generic errors with custom message
    GenericError(String),
}

impl fmt::Display for RetroViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RetroViewError::AudioError(msg) => write!(f, "Audio Error: {}", msg),
            RetroViewError::GraphicsError(msg) => write!(f, "Graphics Error: {}", msg),
            RetroViewError::ConfigError(msg) => write!(f, "Configuration Error: {}", msg),
            RetroViewError::FftError(msg) => write!(f, "FFT Processing Error: {}", msg),
            RetroViewError::WindowError(msg) => write!(f, "Window Error: {}", msg),
            RetroViewError::ThreadError(msg) => write!(f, "Thread Error: {}", msg),
            RetroViewError::IoError(err) => write!(f, "I/O Error: {}", err),
            RetroViewError::GenericError(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for RetroViewError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RetroViewError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for RetroViewError {
    fn from(err: std::io::Error) -> Self {
        RetroViewError::IoError(err)
    }
}

impl From<Box<dyn std::error::Error>> for RetroViewError {
    fn from(err: Box<dyn std::error::Error>) -> Self {
        RetroViewError::GenericError(err.to_string())
    }
}

/// Result type alias for RetroView operations
pub type RetroViewResult<T> = Result<T, RetroViewError>;

/// Validates configuration parameters and returns appropriate errors
pub fn validate_config(fft_size: usize, sample_rate: f32, fps: u32) -> RetroViewResult<()> {
    // Validate FFT size
    if !fft_size.is_power_of_two() {
        return Err(RetroViewError::ConfigError(
            format!("FFT size must be a power of 2, got: {}", fft_size)
        ));
    }

    if fft_size < 512 || fft_size > 8192 {
        return Err(RetroViewError::ConfigError(
            format!("FFT size must be between 512 and 8192, got: {}", fft_size)
        ));
    }

    // Validate sample rate
    if sample_rate <= 0.0 || sample_rate > 192000.0 {
        return Err(RetroViewError::ConfigError(
            format!("Sample rate must be between 0 and 192000 Hz, got: {}", sample_rate)
        ));
    }

    // Validate frame rate
    if fps == 0 || fps > 240 {
        return Err(RetroViewError::ConfigError(
            format!("Frame rate must be between 1 and 240 FPS, got: {}", fps)
        ));
    }

    Ok(())
}

/// Handles graceful shutdown procedures
pub fn graceful_shutdown(error: Option<RetroViewError>, verbose: bool) {
    if let Some(err) = error {
        eprintln!("RetroView encountered an error: {}", err);

        // Provide helpful troubleshooting information
        match err {
            RetroViewError::AudioError(_) => {
                eprintln!("Try running in demo mode with: retroview --demo");
            },
            RetroViewError::GraphicsError(_) => {
                eprintln!("Try console mode with: retroview --console");
            },
            RetroViewError::ConfigError(_) => {
                eprintln!("Check your command line arguments and try again.");
                eprintln!("Use --help for available options.");
            },
            _ => {},
        }
    }

    if verbose {
        println!("RetroView shutdown complete.");
    }
}

/// Macro for creating errors with context
#[macro_export]
macro_rules! retro_error {
    ($error_type:ident, $msg:expr) => {
        crate::error::RetroViewError::$error_type($msg.to_string())
    };
    ($error_type:ident, $fmt:expr, $($arg:tt)*) => {
        crate::error::RetroViewError::$error_type(format!($fmt, $($arg)*))
    };
}

/// Macro for early return on error with context
#[macro_export]
macro_rules! try_retro {
    ($expr:expr, $error_type:ident, $context:expr) => {
        match $expr {
            Ok(val) => val,
            Err(err) => return Err(crate::error::RetroViewError::$error_type(
                format!("{}: {}", $context, err)
            )),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validation() {
        // Valid configuration
        assert!(validate_config(1024, 44100.0, 60).is_ok());

        // Invalid FFT size (not power of 2)
        assert!(validate_config(1000, 44100.0, 60).is_err());

        // Invalid FFT size (too small)
        assert!(validate_config(256, 44100.0, 60).is_err());

        // Invalid sample rate
        assert!(validate_config(1024, 0.0, 60).is_err());

        // Invalid frame rate
        assert!(validate_config(1024, 44100.0, 0).is_err());
    }

    #[test]
    fn test_error_display() {
        let err = RetroViewError::AudioError("Test error".to_string());
        assert_eq!(format!("{}", err), "Audio Error: Test error");
    }
}