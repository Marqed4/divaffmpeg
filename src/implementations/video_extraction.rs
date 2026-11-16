// Extraction screen: pull still frames (or a gif) out of a video.
use ratatui_textarea::TextArea;

use super::shared::{cycle, format_timestamp, new_path_field, default_output_path, parse_timestamp,
    probe_duration, set_extension, strip_quotes, spawn_ffmpeg_job, ExtractionFps, FfmpegJob, FieldSet, MenuState
};

//                      <-- EXTRACTION-ONLY OPTION TYPES -->
// Formats are image formats, not video containers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractionFormat { Jpg, Png, Bmp, Tiff, Webp, Gif }

impl ExtractionFormat {
    const ALL: [ExtractionFormat; 6] = [
        ExtractionFormat::Jpg, ExtractionFormat::Png, ExtractionFormat::Bmp,
        ExtractionFormat::Tiff, ExtractionFormat::Webp, ExtractionFormat::Gif,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Jpg => "🎬 .jpg", Self::Png => "🌐 .png", Self::Bmp => ".bmp",
            Self::Tiff => ".tiff", Self::Webp => "📱 .webp", Self::Gif => "🖼 .gif",
        }
    }

    fn extension(&self) -> &'static str {
        match self {
            Self::Jpg => "jpg", Self::Png => "png", Self::Bmp => "bmp",
            Self::Tiff => "tiff", Self::Webp => "webp", Self::Gif => "gif",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoExtractionField { Input, Start, End, Fps, Format, OutputPath, Run }

impl FieldSet for VideoExtractionField {
    const ALL: &'static [VideoExtractionField] = &[
        VideoExtractionField::Input, VideoExtractionField::OutputPath, VideoExtractionField::Start,
        VideoExtractionField::End, VideoExtractionField::Format, VideoExtractionField::Fps, VideoExtractionField::Run,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::Input => "📂 clip", Self::OutputPath => "💾 output",
            Self::Start => "⏱ start", Self::End => "⏱ end",
            Self::Fps => "fps", Self::Format => "format", Self::Run => "▶ extract",
        }
    }
}

pub type ExtractionMenuState = MenuState<VideoExtractionField>;

//                      <-- EXTRACT SCREEN STATE () -->

pub struct VideoExtractionState {
    pub input_path: TextArea<'static>,
    pub output_file_path: TextArea<'static>,
    pub start_time: TextArea<'static>,
    pub end_time: TextArea<'static>,
    pub menu: ExtractionMenuState,
    pub fps: ExtractionFps,
    pub format: ExtractionFormat,
    /// Clip length from `sync_duration`; `end_time` is clamped to it.
    duration: Option<f64>,
    job: Option<FfmpegJob>,
}

impl VideoExtractionState {
    pub fn new() -> Self {
        Self {
            input_path: new_path_field("C:/Users/you/video.mov"),
            output_file_path: new_path_field("C:/Users/you/frame.jpg"),
            start_time: new_path_field("00:00:00"),
            end_time: new_path_field("00:00:10"),
            menu: ExtractionMenuState::new(),
            fps: ExtractionFps::EveryFrame,
            format: ExtractionFormat::Jpg,
            duration: None,
            job: None,
        }
    }

    /// Probes the input's length and sets `end_time` to it. Call after the input path is confirmed.
    pub fn sync_duration(&mut self) {
        let input = strip_quotes(&self.input_path.lines().join(""));
        if input.trim().is_empty() {
            return;
        }
        if let Some(duration) = probe_duration(&input) {
            self.duration = Some(duration);
            self.end_time = TextArea::new(vec![format_timestamp(duration)]);
        }
    }

    pub fn cycle_value(&mut self, forward: bool) {
        match self.menu.focus_field() {
            VideoExtractionField::Fps => self.fps = cycle(&ExtractionFps::ALL, self.fps, forward),
            VideoExtractionField::Format => self.format = cycle(&ExtractionFormat::ALL, self.format, forward),
            VideoExtractionField::Input | VideoExtractionField::Start | VideoExtractionField::End
                | VideoExtractionField::OutputPath | VideoExtractionField::Run => {},
        }
    }

    pub fn job(&self) -> Option<&FfmpegJob> {
        self.job.as_ref()
    }

    pub fn poll_job(&mut self) {
        if let Some(job) = self.job.as_mut() {
            job.poll();
        }
    }

    pub fn start_extraction(&mut self, log_path: &str) {
        let input = strip_quotes(&self.input_path.lines().join(""));
        if input.trim().is_empty() {
            return;
        }
        let start = self.start_time.lines().join("");
        let mut end = self.end_time.lines().join("");

        // Clamp end to the clip length.
        if let Some(duration) = self.duration {
            if !end.trim().is_empty() && parse_timestamp(&end).is_none_or(|secs| secs > duration) {
                end = format_timestamp(duration);
            }
        }

        let typed_output = strip_quotes(&self.output_file_path.lines().join(""));
        let mut output = if typed_output.trim().is_empty() {
            default_output_path(&input, "frame")
        } else {
            typed_output
        };

        // Swap in the chosen format's extension.
        let ext = self.format.extension();
        set_extension(&mut output, ext);

        // Stills need a numbered name, or every frame overwrites the same file.
        // A gif is one animated file, so it keeps the plain name.
        if self.format != ExtractionFormat::Gif && !output.contains('%') {
            let stem_len = output.len() - ext.len() - 1;
            output.insert_str(stem_len, "_%04d");
        }

        // -ss and -to before -i share the input timeline; -to after -i counts from the seek point.
        let mut args: Vec<String> = vec!["-y".into()];
        if !start.trim().is_empty() {
            args.push("-ss".into());
            args.push(start);
        }
        if !end.trim().is_empty() {
            args.push("-to".into());
            args.push(end);
        }
        args.push("-i".into());
        args.push(input);
        if let Some(fps) = self.fps.value() {
            args.push("-r".into());
            args.push(fps.to_string());
        }
        args.push(output);

        self.job = Some(spawn_ffmpeg_job(args, log_path, "extraction"));
    }
}
