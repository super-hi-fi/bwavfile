extern crate bwavfile;

use bwavfile::ChannelMask;
use bwavfile::Error;
use bwavfile::WaveReader;
use bwavfile::I24;

#[test]
fn test_open() {
    let path = "tests/media/ff_silence.wav";

    match WaveReader::open(path) {
        Ok(_) => (),
        Err(x) => {
            assert!(false, "Opened error.wav with unexpected error {:?}", x)
        }
    }
}

#[test]
fn test_format_silence() -> Result<(), Error> {
    let path = "tests/media/ff_silence.wav";

    let mut w = WaveReader::open(path)?;

    let format = w.format()?;

    assert_eq!(format.sample_rate, 44100);
    assert_eq!(format.channel_count, 1);
    assert_eq!(format.tag as u16, 1);
    Ok(())
}

#[test]
fn test_format_error() {
    let path = "tests/media/error.wav";

    if let Ok(_) = WaveReader::open(path) {
        assert!(false);
    } else {
        assert!(true);
    }
}

#[test]
fn test_frame_count() -> Result<(), Error> {
    let path = "tests/media/ff_silence.wav";

    let mut w = WaveReader::open(path)?;
    let l = w.frame_length()?;
    assert_eq!(l, 44100);

    Ok(())
}

#[test]
fn test_minimal_wave() {
    let path = "tests/media/ff_silence.wav";

    let mut w = WaveReader::open(path).expect("Failure opening file");

    if let Err(Error::NotMinimalWaveFile) = w.validate_minimal() {
        assert!(true);
    } else {
        assert!(false);
    }

    let min_path = "tests/media/ff_minimal.wav";

    let mut w = WaveReader::open(min_path).expect("Failure opening file");

    if let Err(Error::NotMinimalWaveFile) = w.validate_minimal() {
        assert!(false);
    } else {
        assert!(true);
    }
}

#[test]
fn test_read() {
    let path = "tests/media/audacity_16bit.wav";

    let mut w = WaveReader::open(path).expect("Failure opening test file");
    let mut buffer = w.format().unwrap().create_frame_buffer::<i16>(1);

    let mut reader = w.audio_frame_reader().unwrap();

    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], -2823_i16);
    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], 2012_i16);
    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], 4524_i16);
}

#[test]
fn test_locate_multichannel_read() {
    let path = "tests/media/ff_pink.wav";

    let mut w = WaveReader::open(path).expect("Failure opening test file");
    let mut buffer = w.format().unwrap().create_frame_buffer::<I24>(1);

    let mut reader = w.audio_frame_reader().unwrap();

    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], I24::from(332702));
    assert_eq!(buffer[1], I24::from(3258791));
    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], I24::from(-258742)); // 0x800000 = 8388608 // 8129866 - 8388608
    assert_eq!(buffer[1], I24::from(0x0D7EF9));

    assert_eq!(reader.locate(100).unwrap(), 100);
    assert_eq!(reader.read_frames(&mut buffer).unwrap(), 1);
    assert_eq!(buffer[0], I24::from(0x109422));
    assert_eq!(buffer[1], I24::from(-698901)); // 7689707 - 8388608
}

#[test]
fn test_channels_stereo() {
    let path = "tests/media/ff_pink.wav";

    let mut w = WaveReader::open(path).expect("Failure opening test file");
    let channels = w.channels().unwrap();

    assert_eq!(channels.len(), 2);
    assert_eq!(channels[0].index, 0);
    assert_eq!(channels[1].index, 1);
    assert_eq!(channels[0].speaker, ChannelMask::FrontLeft);
    assert_eq!(channels[1].speaker, ChannelMask::FrontRight);
}

#[test]
fn test_channels_mono_no_extended() {
    let path = "tests/media/audacity_16bit.wav";

    let mut w = WaveReader::open(path).expect("Failure opening test file");
    let channels = w.channels().unwrap();

    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].index, 0);
    assert_eq!(channels[0].speaker, ChannelMask::FrontCenter);
}

#[test]
fn test_channels_stereo_no_fmt_extended() {
    let path = "tests/media/pt_24bit_stereo.wav";

    let mut w = WaveReader::open(path).expect("Failure opening test file");
    let channels = w.channels().unwrap();

    assert_eq!(channels.len(), 2);
    assert_eq!(channels[0].index, 0);
    assert_eq!(channels[1].index, 1);
    assert_eq!(channels[0].speaker, ChannelMask::FrontLeft);
    assert_eq!(channels[1].speaker, ChannelMask::FrontRight);
}

///See issue 6 and 7
#[test]
fn test_frame_reader_consumes_reader() {
    // Issue #6
    use bwavfile::{AudioFrameReader, WaveFmt};
    use std::fs::File;
    fn from_wav_filename(
        wav_filename: &str,
    ) -> Result<(WaveFmt, AudioFrameReader<std::io::BufReader<File>>), ()> {
        if let Ok(mut r) = WaveReader::open(&wav_filename) {
            let format = r.format().unwrap();
            let frame_reader = r.audio_frame_reader().unwrap();
            Ok((format, frame_reader))
        } else {
            Err(())
        }
    }

    let _result = from_wav_filename("tests/media/pt_24bit_stereo.wav").unwrap();
}

///See to PR#10
#[test]
fn test_cue_read_sounddevices() {
    let mut f = WaveReader::open("tests/media/sounddevices_6_cue_points.wav").unwrap();
    let cue_points = f.cue_points().unwrap();
    assert_eq!(cue_points.len(), 6);

    assert_eq!(cue_points[0].frame, 0);
    assert_eq!(cue_points[0].length, None);
    assert_eq!(cue_points[0].label, None);
    assert_eq!(cue_points[0].note, None);
    assert_eq!(cue_points[0].offset, 90112);

    assert_eq!(cue_points[1].frame, 0);
    assert_eq!(cue_points[1].length, None);
    assert_eq!(cue_points[1].label, None);
    assert_eq!(cue_points[1].note, None);
    assert_eq!(cue_points[1].offset, 176128);

    assert_eq!(cue_points[2].frame, 0);
    assert_eq!(cue_points[2].length, None);
    assert_eq!(cue_points[2].label, None);
    assert_eq!(cue_points[2].note, None);
    assert_eq!(cue_points[2].offset, 237568);

    assert_eq!(cue_points[3].frame, 0);
    assert_eq!(cue_points[3].length, None);
    assert_eq!(cue_points[3].label, None);
    assert_eq!(cue_points[3].note, None);
    assert_eq!(cue_points[3].offset, 294912);

    assert_eq!(cue_points[4].frame, 0);
    assert_eq!(cue_points[4].length, None);
    assert_eq!(cue_points[4].label, None);
    assert_eq!(cue_points[4].note, None);
    assert_eq!(cue_points[4].offset, 380928);

    assert_eq!(cue_points[5].frame, 0);
    assert_eq!(cue_points[5].length, None);
    assert_eq!(cue_points[5].label, None);
    assert_eq!(cue_points[5].note, None);
    assert_eq!(cue_points[5].offset, 385024);
}

/// Build a 16-bit mono PCM WAV whose `data` chunk is the final chunk,
/// declares `declared_data_size` bytes, is backed by `actual_data_bytes`
/// bytes, and carries no alignment pad byte after it.
fn wav_with_final_data_chunk(declared_data_size: u32, actual_data_bytes: u32) -> Vec<u8> {
    let mut v: Vec<u8> = vec![];
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(4 + (8 + 16) + 8 + actual_data_bytes).to_le_bytes());
    v.extend_from_slice(b"WAVE");
    v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&44100u32.to_le_bytes());
    v.extend_from_slice(&88200u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes()); // block alignment
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&declared_data_size.to_le_bytes());
    v.extend((0..actual_data_bytes).map(|i| i as u8));
    v
}

#[test]
fn test_odd_final_chunk_without_pad_byte() -> Result<(), Error> {
    use std::io::Cursor;

    let wav = wav_with_final_data_chunk(11, 11);
    let mut r = bwavfile::WaveReader::new(Cursor::new(wav))?;
    assert_eq!(r.frame_length()?, 5);

    let mut frames = r.audio_frame_reader()?;
    let mut buffer = vec![0i16; 5];
    assert_eq!(frames.read_frames(&mut buffer)?, 5);
    assert_eq!(frames.read_frames(&mut buffer)?, 0);
    Ok(())
}

#[test]
fn test_chunk_overrunning_eof_is_rejected() {
    use std::io::Cursor;

    let wav = wav_with_final_data_chunk(40, 11);
    assert!(
        bwavfile::WaveReader::new(Cursor::new(wav)).is_err(),
        "a chunk that truly overruns the RIFF extent must still be rejected"
    );
}

/// A physically truncated file: header self-consistent (RIFF and data both
/// declare `declared_data_size`), but only `actual_data_bytes` are present.
fn truncated_wav(declared_data_size: u32, actual_data_bytes: u32) -> Vec<u8> {
    let mut v: Vec<u8> = vec![];
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(4 + (8 + 16) + 8 + declared_data_size).to_le_bytes());
    v.extend_from_slice(b"WAVE");
    v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&44100u32.to_le_bytes());
    v.extend_from_slice(&88200u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes()); // block alignment
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&declared_data_size.to_le_bytes());
    v.extend((1..=actual_data_bytes).map(|i| i as u8));
    v
}

#[test]
fn test_truncated_data_chunk_delivers_partial_frames() {
    use std::io::Cursor;

    // declares 40 frames (80 bytes) but holds only 11 bytes = 5 whole frames
    let r = bwavfile::WaveReader::new(Cursor::new(truncated_wav(80, 11))).unwrap();
    let mut frames = r.audio_frame_reader().unwrap();
    let mut buffer = vec![0i16; 40];
    assert_eq!(frames.read_frames(&mut buffer).unwrap(), 5);
    let expected: Vec<i16> = (0..5)
        .map(|i| i16::from_le_bytes([(2 * i + 1) as u8, (2 * i + 2) as u8]))
        .collect();
    assert_eq!(&buffer[..5], &expected[..]);
    // no progress is possible past the physical end: the error surfaces
    assert!(frames.read_frames(&mut buffer).is_err());
}
