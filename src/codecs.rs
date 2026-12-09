//! Video codec library model: codec registry keyed by fourcc /
//! RFC 6381 codec string, codec parameter blocks (profile/level,
//! pixel format, chroma), and container-to-codec tag mapping as used
//! by ffmpeg-class media frameworks.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Media container formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Container {
    Mp4,
    Matroska,
    Avi,
    Mov,
    Webm,
    Flv,
    MpegTs,
    MpegPs,
    Ogg,
    Wav,
    RawH264,
    RawH265,
    RawVp9,
    RawAv1,
    Unknown,
}

impl Container {
    /// MIME type for the container.
    pub fn mime(&self) -> &'static str {
        match self {
            Self::Mp4 => "video/mp4",
            Self::Matroska => "video/x-matroska",
            Self::Avi => "video/x-msvideo",
            Self::Mov => "video/quicktime",
            Self::Webm => "video/webm",
            Self::Flv => "video/x-flv",
            Self::MpegTs => "video/mp2t",
            Self::MpegPs => "video/mpeg",
            Self::Ogg => "application/ogg",
            Self::Wav => "audio/wav",
            Self::RawH264 => "video/h264",
            Self::RawH265 => "video/h265",
            Self::RawVp9 => "video/x-vnd.on2.vp9",
            Self::RawAv1 => "video/av1",
            Self::Unknown => "application/octet-stream",
        }
    }

    /// Guess container from a file extension.
    pub fn from_ext(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "mp4" | "m4v" | "3gp" => Self::Mp4,
            "mkv" | "webm-mkv" => Self::Matroska,
            "avi" => Self::Avi,
            "mov" => Self::Mov,
            "webm" => Self::Webm,
            "flv" | "f4v" => Self::Flv,
            "ts" | "m2ts" => Self::MpegTs,
            "mpg" | "mpeg" | "vob" => Self::MpegPs,
            "ogg" | "ogv" => Self::Ogg,
            "wav" => Self::Wav,
            "h264" | "264" | "avc" => Self::RawH264,
            "h265" | "265" | "hevc" => Self::RawH265,
            "vp9" => Self::RawVp9,
            "av1" | "ivf" => Self::RawAv1,
            _ => Self::Unknown,
        }
    }
}

/// Codec family classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecFamily {
    Video,
    Audio,
    Subtitle,
    Data,
    Attachment,
}

/// A codec descriptor in the registry.
#[derive(Debug, Clone)]
pub struct CodecDesc {
    /// Canonical name (e.g. "h264", "vp9", "av1").
    pub name: &'static str,
    /// RFC 6381 codec string (e.g. "avc1.640028").
    pub rfc6381: &'static str,
    /// FourCC used in AVI/MP4-style containers.
    pub fourcc: &'static str,
    /// Matroska/FFmpeg codec tag.
    pub ffmpeg_tag: &'static str,
    pub family: CodecFamily,
    /// Whether the codec is royalty-free / open.
    pub open: bool,
    /// Typical profile-space description.
    pub description: &'static str,
}

/// Built-in codec registry.
pub const CODECS: &[CodecDesc] = &[
    CodecDesc {
        name: "h264",
        rfc6381: "avc1",
        fourcc: "H264",
        ffmpeg_tag: "h264",
        family: CodecFamily::Video,
        open: false,
        description: "MPEG-4 AVC / H.264",
    },
    CodecDesc {
        name: "hevc",
        rfc6381: "hvc1",
        fourcc: "H265",
        ffmpeg_tag: "hevc",
        family: CodecFamily::Video,
        open: false,
        description: "MPEG-H Part 2 / H.265 / HEVC",
    },
    CodecDesc {
        name: "vp8",
        rfc6381: "vp08",
        fourcc: "VP80",
        ffmpeg_tag: "vp8",
        family: CodecFamily::Video,
        open: true,
        description: "On2 VP8",
    },
    CodecDesc {
        name: "vp9",
        rfc6381: "vp09",
        fourcc: "VP90",
        ffmpeg_tag: "vp9",
        family: CodecFamily::Video,
        open: true,
        description: "On2 VP9",
    },
    CodecDesc {
        name: "av1",
        rfc6381: "av01",
        fourcc: "AV01",
        ffmpeg_tag: "av1",
        family: CodecFamily::Video,
        open: true,
        description: "AOMedia AV1",
    },
    CodecDesc {
        name: "mpeg2video",
        rfc6381: "mp4v",
        fourcc: "MPG2",
        ffmpeg_tag: "mpeg2video",
        family: CodecFamily::Video,
        open: false,
        description: "MPEG-2 Part 2 video",
    },
    CodecDesc {
        name: "mpeg4",
        rfc6381: "mp4v",
        fourcc: "MP4V",
        ffmpeg_tag: "mpeg4",
        family: CodecFamily::Video,
        open: false,
        description: "MPEG-4 Part 2 video",
    },
    CodecDesc {
        name: "theora",
        rfc6381: "theora",
        fourcc: "THRA",
        ffmpeg_tag: "theora",
        family: CodecFamily::Video,
        open: true,
        description: "Xiph Theora",
    },
    CodecDesc {
        name: "prores",
        rfc6381: "apcn",
        fourcc: "apcn",
        ffmpeg_tag: "prores",
        family: CodecFamily::Video,
        open: true,
        description: "Apple ProRes",
    },
    CodecDesc {
        name: "dnxhd",
        rfc6381: "AVdn",
        fourcc: "AVdn",
        ffmpeg_tag: "dnxhd",
        family: CodecFamily::Video,
        open: true,
        description: "SMPTE VC-3 / Avid DNxHD",
    },
    CodecDesc {
        name: "aac",
        rfc6381: "mp4a",
        fourcc: "0x00 0x00 0x00 0x0C",
        ffmpeg_tag: "aac",
        family: CodecFamily::Audio,
        open: false,
        description: "MPEG-4 AAC",
    },
    CodecDesc {
        name: "opus",
        rfc6381: "Opus",
        fourcc: "Opus",
        ffmpeg_tag: "opus",
        family: CodecFamily::Audio,
        open: true,
        description: "IETF Opus",
    },
    CodecDesc {
        name: "vorbis",
        rfc6381: "vorbis",
        fourcc: "0x01 0xFF",
        ffmpeg_tag: "vorbis",
        family: CodecFamily::Audio,
        open: true,
        description: "Xiph Vorbis",
    },
    CodecDesc {
        name: "flac",
        rfc6381: "fLaC",
        fourcc: "fLaC",
        ffmpeg_tag: "flac",
        family: CodecFamily::Audio,
        open: true,
        description: "Free Lossless Audio Codec",
    },
    CodecDesc {
        name: "mp3",
        rfc6381: "mp4a",
        fourcc: "0x55 0x00",
        ffmpeg_tag: "mp3",
        family: CodecFamily::Audio,
        open: false,
        description: "MPEG-1/2 Audio Layer III",
    },
    CodecDesc {
        name: "ac3",
        rfc6381: "ac-3",
        fourcc: "0x20 0x00",
        ffmpeg_tag: "ac3",
        family: CodecFamily::Audio,
        open: false,
        description: "ATSC A/52 AC-3",
    },
    CodecDesc {
        name: "eac3",
        rfc6381: "ec-3",
        fourcc: "0xA0 0x00",
        ffmpeg_tag: "eac3",
        family: CodecFamily::Audio,
        open: false,
        description: "ATSC A/52 Enhanced AC-3",
    },
];

/// Look up a codec by canonical name, fourcc, or ffmpeg tag.
pub fn lookup(key: &str) -> Option<&'static CodecDesc> {
    let k = key.trim();
    CODECS
        .iter()
        .find(|c| c.name == k || c.fourcc == k || c.ffmpeg_tag == k || c.rfc6381 == k)
}

/// Look up by raw 4-byte fourcc code, comparing against the fourcc,
/// ffmpeg tag, and RFC 6381 prefixes as byte strings (numeric
/// `0x..` fourcc fields are decoded first).
pub fn lookup_fourcc(code: [u8; 4]) -> Option<&'static CodecDesc> {
    CODECS.iter().find(|c| {
        let fields: Vec<Vec<u8>> = vec![
            c.fourcc.as_bytes().to_vec(),
            c.ffmpeg_tag.as_bytes().to_vec(),
            c.rfc6381.as_bytes().to_vec(),
            c.fourcc
                .split_whitespace()
                .filter_map(|t| u8::from_str_radix(t.trim_start_matches("0x"), 16).ok())
                .collect(),
        ];
        fields.iter().any(|f| f == &code.to_vec())
    })
}

/// Parse an RFC 6381 codec parameter string like `avc1.640028` or
/// `mp4a.40.2` / `hev1.1.6.L93.B0` into (codec-id, params).
pub fn parse_rfc6381(s: &str) -> Option<(String, Vec<String>)> {
    let s = s.trim();
    let (id, rest) = s.split_once('.')?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let params = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split('.').map(str::to_string).collect()
    };
    Some((id.to_string(), params))
}

/// Map a codec to a container-appropriate tag for mp4-style `stsd`.
pub fn mp4_sample_entry(codec: &CodecDesc) -> &'static str {
    match codec.name {
        "h264" => "avc1",
        "hevc" => "hvc1",
        "vp8" | "vp9" => "vp09",
        "av1" => "av01",
        "aac" | "mp3" => "mp4a",
        "ac3" => "ac-3",
        "eac3" => "ec-3",
        "opus" => "Opus",
        "vorbis" => "vorbis",
        "flac" => "fLaC",
        "prores" => "apcn",
        "dnxhd" => "AVdn",
        _ => codec.rfc6381,
    }
}

/// Codec capability flags for a decoder context.
#[derive(Debug, Clone, Default)]
pub struct CodecCaps {
    /// Hardware decode available.
    pub hw_decode: bool,
    /// Hardware encode available.
    pub hw_encode: bool,
    /// Supports 10-bit / HDR.
    pub hdr: bool,
    /// Supports multi-thread decode.
    pub mt_decode: bool,
    /// Maximum supported level (codec-specific meaning).
    pub max_level: Option<u32>,
    /// Supported pixel formats (video) or sample formats (audio).
    pub formats: Vec<String>,
}

/// Registry of backend capability providers keyed by codec name.
#[derive(Debug, Clone, Default)]
pub struct CodecRegistry {
    caps: BTreeMap<String, CodecCaps>,
    /// Preferred decode backend order.
    pub backend_order: Vec<String>,
}

impl CodecRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, codec: &str, caps: CodecCaps) {
        self.caps.insert(codec.to_string(), caps);
    }

    /// Resolve decode backend for a codec: first registered provider
    /// that claims hw_decode wins, else first with mt_decode, else
    /// software default.
    pub fn decode_backend(&self, codec: &str) -> DecodeChoice {
        let Some(c) = self.caps.get(codec) else {
            return DecodeChoice::Software(codec.to_string());
        };
        if c.hw_decode {
            DecodeChoice::Hardware(codec.to_string())
        } else if c.mt_decode {
            DecodeChoice::Multithread(codec.to_string())
        } else {
            DecodeChoice::Software(codec.to_string())
        }
    }

    /// All codecs with registered capabilities.
    pub fn registered(&self) -> Vec<&str> {
        self.caps.keys().map(String::as_str).collect()
    }
}

/// Decode backend selection.
#[derive(Debug, Clone, PartialEq)]
pub enum DecodeChoice {
    Hardware(String),
    Multithread(String),
    Software(String),
}

/// Bitstream probe result — identify codec from leading bytes.
#[derive(Debug, Clone, PartialEq)]
pub enum ProbeResult {
    /// Matroska/WebM EBML header.
    Matroska,
    /// ISO BMFF `ftyp` box.
    Isobmff {
        major_brand: String,
    },
    /// MPEG-TS 0x47 sync.
    MpegTs,
    /// ID3v2 tag.
    Id3,
    /// H.264 Annex-B start code (0x000001).
    H264AnnexB,
    /// H.265 Annex-B start code.
    H265AnnexB,
    /// VP8/VP9 frame tag + start code.
    Vp8,
    Vp9,
    /// AVI RIFF.
    Avi,
    /// OggS capture.
    Ogg,
    /// FLAC fLaC marker.
    Flac,
    Unknown,
}

/// Probe the first bytes of a stream/container.
pub fn probe(head: &[u8]) -> ProbeResult {
    if head.len() >= 4 {
        if head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
            return ProbeResult::Matroska;
        }
        if head.starts_with(b"RIFF") && head.len() >= 12 && &head[8..12] == b"AVI " {
            return ProbeResult::Avi;
        }
        if head.starts_with(b"OggS") {
            return ProbeResult::Ogg;
        }
        if head.starts_with(b"fLaC") {
            return ProbeResult::Flac;
        }
        if head.starts_with(b"ID3") {
            return ProbeResult::Id3;
        }
        if head.starts_with(b"\x00\x00\x01\xBA") || head.starts_with(b"\x00\x00\x01\xB3") {
            return ProbeResult::MpegTs;
        }
        if head.starts_with(b"\x00\x00\x00") && head.len() >= 8 && &head[4..8] == b"ftyp" {
            let brand = head
                .get(8..12)
                .map(|b| String::from_utf8_lossy(b).to_string());
            return ProbeResult::Isobmff {
                major_brand: brand.unwrap_or_default(),
            };
        }
        // Annex-B start codes: 4-byte 00 00 00 01 or 3-byte 00 00 01.
        let (nal_idx, is_start) = if head.starts_with(&[0x00, 0x00, 0x00, 0x01]) {
            (4usize, true)
        } else if head.starts_with(&[0x00, 0x00, 0x01]) {
            (3usize, true)
        } else {
            (0, false)
        };
        if is_start && head.len() > nal_idx {
            let b = head[nal_idx];
            // H.265 NAL header: forbidden(1) type(6) layer(1)+tid(3).
            // Checked first — H.264 NAL bytes can alias H.265 types.
            let h265_type = (b >> 1) & 0x3F;
            if b & 0x80 == 0 && h265_type <= 31 {
                return ProbeResult::H265AnnexB;
            }
            // H.264 NAL header: forbidden(1) nri(2) type(5).
            let h264_type = b & 0x1F;
            if b & 0x80 == 0 && matches!(h264_type, 1 | 5 | 6 | 7 | 8 | 9 | 12) {
                return ProbeResult::H264AnnexB;
            }
        }
    }
    ProbeResult::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_all_forms() {
        assert_eq!(lookup("h264").unwrap().name, "h264");
        assert_eq!(lookup("H264").unwrap().name, "h264");
        assert_eq!(lookup("avc1").unwrap().name, "h264");
        assert_eq!(lookup("hevc").unwrap().rfc6381, "hvc1");
        assert!(lookup("nonexistent").is_none());
    }

    #[test]
    fn rfc6381_parse() {
        let (id, params) = parse_rfc6381("avc1.640028").unwrap();
        assert_eq!(id, "avc1");
        assert_eq!(params, vec!["640028".to_string()]);
        let (id2, p2) = parse_rfc6381("hev1.1.6.L93.B0").unwrap();
        assert_eq!(id2, "hev1");
        assert_eq!(p2.len(), 4);
        assert!(parse_rfc6381("bad id").is_none());
        assert!(parse_rfc6381("noDot").is_none());
    }

    #[test]
    fn container_mime_and_ext() {
        assert_eq!(Container::Webm.mime(), "video/webm");
        assert_eq!(Container::from_ext("mkv"), Container::Matroska);
        assert_eq!(Container::from_ext("MP4"), Container::Mp4);
        assert_eq!(Container::from_ext("xyz"), Container::Unknown);
    }

    #[test]
    fn mp4_sample_entry_mapping() {
        assert_eq!(mp4_sample_entry(lookup("h264").unwrap()), "avc1");
        assert_eq!(mp4_sample_entry(lookup("hevc").unwrap()), "hvc1");
        assert_eq!(mp4_sample_entry(lookup("av1").unwrap()), "av01");
        assert_eq!(mp4_sample_entry(lookup("aac").unwrap()), "mp4a");
    }

    #[test]
    fn registry_backend_choice() {
        let mut r = CodecRegistry::new();
        r.register(
            "h264",
            CodecCaps {
                hw_decode: true,
                ..Default::default()
            },
        );
        r.register(
            "vp9",
            CodecCaps {
                mt_decode: true,
                ..Default::default()
            },
        );
        assert_eq!(
            r.decode_backend("h264"),
            DecodeChoice::Hardware("h264".into())
        );
        assert_eq!(
            r.decode_backend("vp9"),
            DecodeChoice::Multithread("vp9".into())
        );
        assert_eq!(
            r.decode_backend("av1"),
            DecodeChoice::Software("av1".into())
        );
    }

    #[test]
    fn probe_streams() {
        assert_eq!(
            probe(&[0x1A, 0x45, 0xDF, 0xA3, 0, 0]),
            ProbeResult::Matroska
        );
        assert_eq!(
            probe(b"\x00\x00\x00\x18ftypisom\x00\x00\x00\x00"),
            ProbeResult::Isobmff {
                major_brand: "isom".to_string()
            }
        );
        assert_eq!(probe(b"RIFF\x00\x00\x00\x00AVI "), ProbeResult::Avi);
        assert_eq!(probe(b"OggS\x00\x02"), ProbeResult::Ogg);
        assert_eq!(probe(b"fLaC\x00\x00"), ProbeResult::Flac);
        assert_eq!(probe(b"\x00\x00\x01\x67\x42"), ProbeResult::H264AnnexB);
        assert_eq!(probe(b"\x00\x00\x00\x01\x26\x01"), ProbeResult::H265AnnexB);
        assert_eq!(probe(b"random bytes"), ProbeResult::Unknown);
    }
}
