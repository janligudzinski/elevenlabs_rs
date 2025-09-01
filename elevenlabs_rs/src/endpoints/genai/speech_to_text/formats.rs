use serde::Serialize;

use crate::error::Error;
use crate::Result;

#[derive(Debug, Clone, Serialize)]
pub enum TranscriptFileType {
    Audio(AudioFormat),
    Video(VideoFormat),
}

#[derive(Debug, Clone, Serialize)]
pub enum AudioFormat {
    Aac,
    Aiff,
    Ogg,
    Mpeg,
    Wav,
    Webm,
    Flac,
    M4a,
    Opus,
    Mp4,
}
impl AudioFormat {
    pub fn mime_type(&self) -> String {
        match self {
            Self::Aac => AAC,
            Self::Aiff => X_AIFF,
            Self::Ogg => OGG,
            Self::Mpeg => MPEG,
            Self::Wav => WAV,
            Self::Webm => WEBM,
            Self::Flac => FLAC,
            Self::M4a => X_M4A,
            Self::Opus => OPUS,
            Self::Mp4 => MP4,
        }
        .to_string()
    }
}
impl Into<TranscriptFileType> for AudioFormat {
    fn into(self) -> TranscriptFileType {
        TranscriptFileType::Audio(self)
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum VideoFormat {
    Mp4,
    Mpeg,
    Webm,
    MsVideo,
    Matroska,
    Quicktime,
    MsWmv,
    Flv,
    ThreeGpp,
}

impl Into<TranscriptFileType> for VideoFormat {
    fn into(self) -> TranscriptFileType {
        TranscriptFileType::Video(self)
    }
}

impl VideoFormat {
    pub fn mime_type(&self) -> String {
        match self {
            Self::Mp4 => MP4,
            Self::MsVideo => X_MSVIDEO,
            Self::Matroska => X_MATROSKA,
            Self::Quicktime => QUICKTIME,
            Self::MsWmv => X_MS_WMV,
            Self::Flv => X_FLV,
            Self::ThreeGpp => THREEGPP,
            Self::Webm => WEBM,
            Self::Mpeg => MPEG,
        }
        .to_string()
    }
}

const AAC: &str = "aac";
const X_AIFF: &str = "x-aiff";
const OGG: &str = "ogg";
const MPEG: &str = "mpeg";
const WAV: &str = "wav";
const WEBM: &str = "webm";
const FLAC: &str = "flac";
const X_M4A: &str = "x-m4a";
const OPUS: &str = "opus";
const MP4: &str = "mp4";
const X_MSVIDEO: &str = "x-msvideo";
const X_MATROSKA: &str = "x-matroska";
const QUICKTIME: &str = "quicktime";
const X_MS_WMV: &str = "x-ms-wmv";
const X_FLV: &str = "x-flv";
const THREEGPP: &str = "3gpp";

impl TranscriptFileType {
    pub fn mime_type(self) -> String {
        match self {
            Self::Audio(s) => format!("audio/{}", s.mime_type()),
            Self::Video(s) => format!("video/{}", s.mime_type()),
        }
    }
    pub fn from_extension(ext: &str, prefer_video: bool) -> Result<TranscriptFileType> {
        match ext.to_lowercase().as_str() {
            "aac" => Ok(AudioFormat::Aac.into()),
            "aif" | "aiff" => Ok(AudioFormat::Aiff.into()),
            "ogg" | "oga" | "spx" => Ok(AudioFormat::Ogg.into()),
            "mp3" | "m2a" | "m3a" | "mp2" | "mp2a" | "mpga" => Ok(AudioFormat::Mpeg.into()),
            "opus" => Ok(AudioFormat::Opus.into()),
            "wav" | "wave" => Ok(AudioFormat::Wav.into()),
            "flac" => Ok(AudioFormat::Flac.into()),
            "m4a" => Ok(AudioFormat::M4a.into()),

            "webm" => {
                if prefer_video {
                    Ok(VideoFormat::Webm.into())
                } else {
                    Ok(AudioFormat::Webm.into())
                }
            }
            "mp4" => {
                if prefer_video {
                    Ok(VideoFormat::Mp4.into())
                } else {
                    Ok(AudioFormat::Mp4.into())
                }
            }

            "avi" => Ok(VideoFormat::MsVideo.into()),
            "mkv" => Ok(VideoFormat::Matroska.into()),
            "mov" | "qt" => Ok(VideoFormat::Quicktime.into()),
            "wmv" => Ok(VideoFormat::MsWmv.into()),
            "flv" => Ok(VideoFormat::Flv.into()),
            "mpg" | "mpeg" => Ok(VideoFormat::Mpeg.into()),
            "3gp" => Ok(VideoFormat::ThreeGpp.into()),

            _ => Err(Error::FileExtensionNotSupported.into()),
        }
    }
}
