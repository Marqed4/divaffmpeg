// Extract audio screen: lift the audio track off a video, copy or re-encode.

use ratatui_textarea::TextArea;

use super::shared::{
    cycle, default_output_path, new_path_field, strip_quotes, spawn_ffmpeg_job,
    FfmpegJob, FieldSet, MenuState,
};
use super::audio_convert::{force_extension, push_encode_args, AudioBitrate, AudioFormat};

//                      <-- EXTRACT-ONLY OPTION TYPES -->
// Copy mode lifts the existing track as-is (instant, lossless) if the container accepts it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractMode { Copy, Encode }

impl ExtractMode {
    pub const ALL: [ExtractMode; 2] = [ExtractMode::Copy, ExtractMode::Encode];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Copy => "⚡ copy", Self::Encode => "♻ re-encode",
        }
    }
}

//                      <-- EXTRACT FIELDS (lift the audio track off a video) -->

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioExtractField { InputPath, OutputPath, Mode, Format, Bitrate, Run }

impl FieldSet for AudioExtractField {
    const ALL: &'static [AudioExtractField] = &[
        AudioExtractField::InputPath, AudioExtractField::OutputPath, AudioExtractField::Mode,
        AudioExtractField::Format, AudioExtractField::Bitrate, AudioExtractField::Run,
    ];

    fn label(&self) -> &'static str {
        match self {
            Self::InputPath => "📂 video", Self::OutputPath => "💾 output",
            Self::Mode => "mode", Self::Format => "format",
            Self::Bitrate => "bitrate", Self::Run => "▶ extract",
        }
    }
}

pub type AudioExtractMenuState = MenuState<AudioExtractField>;

//                      <-- EXTRACT SCREEN STATE (lift the audio track off a video) -->
pub struct AudioExtractState {
    pub input_file_path: TextArea<'static>,
    pub output_file_path: TextArea<'static>,
    pub menu: AudioExtractMenuState,
    pub mode: ExtractMode,
    pub format: AudioFormat,
    pub bitrate: AudioBitrate,
    job: Option<FfmpegJob>,
}

impl AudioExtractState {
    pub fn new() -> Self {
        Self {
            input_file_path: new_path_field("C:/Users/you/video.mp4"),
            output_file_path: new_path_field("(optional) C:/Users/you/audio.m4a"),
            menu: AudioExtractMenuState::new(),
            mode: ExtractMode::Copy,
            format: AudioFormat::M4a,
            bitrate: AudioBitrate::Auto,
            job: None,
        }
    }

    pub fn cycle_value(&mut self, forward: bool) {
        match self.menu.focus_field() {
            AudioExtractField::Mode => self.mode = cycle(&ExtractMode::ALL, self.mode, forward),
            AudioExtractField::Format => self.format = cycle(&AudioFormat::ALL, self.format, forward),
            AudioExtractField::Bitrate => self.bitrate = cycle(&AudioBitrate::ALL, self.bitrate, forward),
            AudioExtractField::InputPath | AudioExtractField::OutputPath | AudioExtractField::Run => {},
        }
    }

    /// Copy mode ignores bitrate and codec, so the screen dims both fields.
    pub fn encode_options_ignored(&self) -> bool {
        self.mode == ExtractMode::Copy
    }

    pub fn job(&self) -> Option<&FfmpegJob> {
        self.job.as_ref()
    }

    pub fn poll_job(&mut self) {
        if let Some(job) = self.job.as_mut() {
            job.poll();
        }
    }

    /// `-vn` drops the picture. Copy adds `-c:a copy` (fails in the log if the container
    /// rejects the codec); re-encode uses the picked format.
    pub fn start_extraction(&mut self, log_path: &str) {
        let input = strip_quotes(&self.input_file_path.lines().join(""));
        if input.trim().is_empty() {
            return;
        }

        let typed_output = strip_quotes(&self.output_file_path.lines().join(""));
        let blank_output = typed_output.trim().is_empty();
        let mut output = if blank_output {
            default_output_path(&input, "audio")
        } else {
            typed_output
        };

        let mut args: Vec<String> = vec!["-y".into(), "-i".into(), input, "-vn".into()];

        match self.mode {
            ExtractMode::Copy => {
                // Typed extension is kept (copy ignores the format picker). A blank one inherits
                // the video's extension, so the picker's is forced to avoid an audio file named .mp4.
                if blank_output {
                    force_extension(&mut output, self.format);
                }
                args.push("-c:a".into());
                args.push("copy".into());
            },
            ExtractMode::Encode => {
                force_extension(&mut output, self.format);
                push_encode_args(&mut args, self.format, self.bitrate, None, None);
            },
        }

        args.push(output);

        self.job = Some(spawn_ffmpeg_job(args, log_path, "audio extract"));
    }
}
