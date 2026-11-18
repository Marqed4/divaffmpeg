// Image Convert screen, plus the image option types and quality helpers the other image screens share.
use ratatui_textarea::TextArea;

use super::shared::{
    cycle, default_output_path, new_path_field, set_extension, strip_quotes, spawn_ffmpeg_job,
    FfmpegJob, FieldSet, MenuState,
};

//                      <-- IMAGE-WIDE OPTION TYPES -->
// Convert owns these (like audio_convert.rs); the other image screens borrow them.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat { Png, Jpg, Webp, Bmp, Tiff, Gif }

impl ImageFormat {
    pub const ALL: [ImageFormat; 6] = [
        ImageFormat::Png, ImageFormat::Jpg, ImageFormat::Webp,
        ImageFormat::Bmp, ImageFormat::Tiff, ImageFormat::Gif,
    ];

    /// Formats Compress offers (the two with a quality dial).
    pub const COMPRESS_ALL: [ImageFormat; 2] = [ImageFormat::Jpg, ImageFormat::Webp];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Png => "💎 .png", Self::Jpg => "📷 .jpg", Self::Webp => "🌐 .webp",
            Self::Bmp => ".bmp", Self::Tiff => ".tiff", Self::Gif => "🖼 .gif",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::Png => "png", Self::Jpg => "jpg", Self::Webp => "webp",
            Self::Bmp => "bmp", Self::Tiff => "tiff", Self::Gif => "gif",
        }
    }

    /// Only JPG and WebP have a quality dial; callers check this before pushing quality args.
    pub fn has_quality(&self) -> bool {
        matches!(self, Self::Jpg | Self::Webp)
    }
}

// Quality is 1-100 in steps of five, not the encoder's own scale (JPG -q:v is 2 best to 31 worst).
pub const QUALITY_MIN: u8 = 1;
pub const QUALITY_MAX: u8 = 100;
const QUALITY_STEP: u8 = 5;

/// Plain-language read of a quality value, shown next to the slider.
pub fn quality_label(q: u8) -> &'static str {
    match q {
        0..=29 => "🪨 tiny file, visibly rough",
        30..=59 => "📉 small file, some softness",
        60..=84 => "⚖ good balance",
        _ => "✨ near-lossless, big file",
    }
}

pub fn quality_ratio(q: u8) -> f64 {
    (q.saturating_sub(QUALITY_MIN) as f64) / ((QUALITY_MAX - QUALITY_MIN) as f64)
}

/// Steps a quality value one notch, clamped to the slider's range.
pub fn step_quality(q: u8, forward: bool) -> u8 {
    if forward {
        q.saturating_add(QUALITY_STEP).min(QUALITY_MAX)
    } else {
        q.saturating_sub(QUALITY_STEP).max(QUALITY_MIN)
    }
}

/// Pushes the quality flag for the format, mapping the 1-100 slider to the encoder's scale.
pub fn push_quality_args(args: &mut Vec<String>, format: ImageFormat, quality: u8) {
    match format {
        ImageFormat::Jpg => {
            // 100 -> 2 (best), 1 -> 31 (worst).
            let q = quality.clamp(QUALITY_MIN, QUALITY_MAX) as f64;
            let qv = (31.0 - (q - 1.0) * 29.0 / 99.0).round() as u32;
            args.push("-q:v".into());
            args.push(qv.clamp(2, 31).to_string());
        },
        ImageFormat::Webp => {
            args.push("-quality".into());
            args.push(quality.to_string());
        },
        ImageFormat::Png | ImageFormat::Bmp | ImageFormat::Tiff | ImageFormat::Gif => {},
    }
}

/// For screens that keep the input format: ffmpeg's default JPG/WebP quality is soft, so
/// pick a high setting from the output extension.
pub fn push_keep_quality_args(args: &mut Vec<String>, output: &str) {
    let lower = output.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        args.push("-q:v".into());
        args.push("2".into());
    } else if lower.ends_with(".webp") {
        args.push("-quality".into());
        args.push("95".into());
    }
}

/// Replaces the typed extension with the chosen format's own.
pub fn force_image_extension(output: &mut String, format: ImageFormat) {
    set_extension(output, format.extension());
}

/// The typed output path, or a `name_suffix.ext` next to the input if blank.
pub fn resolve_output(input: &str, typed: String, suffix: &str) -> String {
    if typed.trim().is_empty() {
        default_output_path(input, suffix)
    } else {
        typed
    }
}

//                      <-- IMAGE CONVERT FIELDS (format + quality only) -->

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageConvertField { InputPath, OutputPath, Format, Quality, Run }

impl FieldSet for ImageConvertField {
    const ALL: &'static [ImageConvertField] = &[
        ImageConvertField::InputPath, ImageConvertField::OutputPath,
        ImageConvertField::Format, ImageConvertField::Quality, ImageConvertField::Run,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::InputPath => "📂 input", Self::OutputPath => "💾 output",
            Self::Format => "format", Self::Quality => "quality",
            Self::Run => "▶ convert",
        }
    }
}

pub type ImageConvertMenuState = MenuState<ImageConvertField>;

//                      <-- IMAGE CONVERT SCREEN STATE -->
pub struct ImageConvertState {
    pub input_file_path: TextArea<'static>,
    pub output_file_path: TextArea<'static>,
    pub menu: ImageConvertMenuState,
    pub format: ImageFormat,
    pub quality: u8,
    job: Option<FfmpegJob>,
}

impl ImageConvertState {
    pub fn new() -> Self {
        Self {
            input_file_path: new_path_field("C:/Users/you/photo.png"),
            output_file_path: new_path_field("C:/Users/you/photo.jpg"),
            menu: ImageConvertMenuState::new(),
            format: ImageFormat::Jpg,
            quality: 90,
            job: None,
        }
    }

    pub fn cycle_value(&mut self, forward: bool) {
        match self.menu.focus_field() {
            ImageConvertField::Format => self.format = cycle(&ImageFormat::ALL, self.format, forward),
            ImageConvertField::Quality => self.quality = step_quality(self.quality, forward),
            ImageConvertField::InputPath | ImageConvertField::OutputPath | ImageConvertField::Run => {},
        }
    }

    pub fn quality_text(&self) -> String {
        format!("{}%", self.quality)
    }

    /// True when the format has no quality dial, so the screen shows "n/a".
    pub fn quality_ignored(&self) -> bool {
        !self.format.has_quality()
    }

    pub fn job(&self) -> Option<&FfmpegJob> {
        self.job.as_ref()
    }

    pub fn poll_job(&mut self) {
        if let Some(job) = self.job.as_mut() {
            job.poll();
        }
    }

    pub fn start_convert(&mut self, log_path: &str) {
        let input = strip_quotes(&self.input_file_path.lines().join(""));
        let mut output = strip_quotes(&self.output_file_path.lines().join(""));
        if input.trim().is_empty() || output.trim().is_empty() {
            return;
        }

        force_image_extension(&mut output, self.format);

        // One frame only; also stops ffmpeg complaining about image sequence patterns.
        let mut args: Vec<String> = vec!["-y".into(), "-i".into(), input, "-frames:v".into(), "1".into()];
        push_quality_args(&mut args, self.format, self.quality);
        args.push(output);

        self.job = Some(spawn_ffmpeg_job(args, log_path, "image convert"));
    }
}
