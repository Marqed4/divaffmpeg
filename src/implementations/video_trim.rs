// Trim screen: cut a time range from a clip without re-encoding.
use ratatui_textarea::TextArea;

use super::shared::{default_output_path, format_timestamp, new_path_field, parse_timestamp,
    probe_duration, spawn_ffmpeg_job, FfmpegJob, FieldSet, MenuState};

//                      <-- TRIM FIELDS (cut a range, no re-encode) -->

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoTrimField { InputPath, OutputPath, Start, End, Run }

impl FieldSet for VideoTrimField {
    const ALL: &'static [VideoTrimField] = &[
        VideoTrimField::InputPath, VideoTrimField::OutputPath, VideoTrimField::Start, VideoTrimField::End, VideoTrimField::Run,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::InputPath => "📂 input", Self::OutputPath => "💾 output",
            Self::Start => "⏱ start", Self::End => "⏱ end", Self::Run => "▶ trim",
        }
    }
}

pub type TrimMenuState = MenuState<VideoTrimField>;

//                      <-- TRIM SCREEN STATE (cut a range, no re-encode) -->
pub struct VideoTrimState {
    pub input_file_path: TextArea<'static>,
    pub output_file_path: TextArea<'static>,
    pub start_time: TextArea<'static>,
    pub end_time: TextArea<'static>,
    pub menu: TrimMenuState,
    /// Clip length from `sync_duration`; `end_time` is clamped to it.
    duration: Option<f64>,
    job: Option<FfmpegJob>,
}

impl VideoTrimState {
    pub fn new() -> Self {
        Self {
            input_file_path: new_path_field("C:/Users/you/video.mov"),
            output_file_path: new_path_field("(optional) C:/Users/you/output.mov"),
            start_time: new_path_field("00:00:00"),
            end_time: new_path_field("00:00:10"),
            menu: TrimMenuState::new(),
            duration: None,
            job: None,
        }
    }

    /// Probes the input's length and sets `end_time` to it. Call after the input path is confirmed.
    pub fn sync_duration(&mut self) {
        let input = super::shared::strip_quotes(&self.input_file_path.lines().join(""));
        if input.trim().is_empty() {
            return;
        }
        if let Some(duration) = probe_duration(&input) {
            self.duration = Some(duration);
            self.end_time = TextArea::new(vec![format_timestamp(duration)]);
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

    /// Cuts a time range with stream copy (no re-encode).
    pub fn start_trim(&mut self, log_path: &str) {
        let input = super::shared::strip_quotes(&self.input_file_path.lines().join(""));
        let start = self.start_time.lines().join("");
        let mut end = self.end_time.lines().join("");
        if input.trim().is_empty() || start.trim().is_empty() || end.trim().is_empty() {
            return;
        }

        // Clamp end to the clip length.
        if let Some(duration) = self.duration {
            if parse_timestamp(&end).is_none_or(|secs| secs > duration) {
                end = format_timestamp(duration);
            }
        }

        let typed_output = super::shared::strip_quotes(&self.output_file_path.lines().join(""));
        let output = if typed_output.trim().is_empty() {
            default_output_path(&input, "trimmed")
        } else {
            typed_output
        };

        // -ss/-to before -i: fast input-side seek; -c copy skips re-encoding.
        let args: Vec<String> = vec![
            "-y".into(), "-ss".into(), start, "-to".into(), end,
            "-i".into(), input, "-c".into(), "copy".into(), output,
        ];

        self.job = Some(spawn_ffmpeg_job(args, log_path, "trim"));
    }
}
