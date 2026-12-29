# media

Reads audio files into memory, writes them, and changes what is in them.

```blood
let song = media.decode_file(path, 48_000)?
let peaks = media.PeakCache.open()?.get_or_compute(path, song)?
```

| Package | What it does |
|---|---|
| `media` | decoding and encoding files, the peak cache, sessions of the audio editor |
| `media.signal` | resampling, stretching, peaks, loudness |
| `media.edit` | the document of the audio editor, its operations and undo |
| `media.pitch` | the pitch of one voice: following it, splitting it into notes, changing and rendering them |

Only `media` touches files. The other three have no capabilities.

## Formats

| | Reads | Writes |
|---|---|---|
| WAV, AIFF, AIFC, CAF | yes, also MP3 inside WAV and CAF | WAV with 32 bit floats |
| FLAC, also in Ogg | yes | 16 and 24 bits |
| MP3, Vorbis | yes | yes |
| AAC, Apple Lossless (ADTS, MP4, CAF) | yes | no |

Matroska and WebM are not read. symphonia, which the Rust code uses, reads them.

## Resampling

The resampler works on blocks in the frequency domain, as `rubato` does. The packages that come with Blood have one in `audio`, a polyphase filter, which is not good enough here. Measured with 60 seconds of mono audio, the fastest of five runs on an Apple Silicon Mac:

| | This package | rubato 5.1.0 | `audio` of Blood 0.0.26 |
|---|---|---|---|
| Ripple up to 18 kHz | 0.0000012 dB | 0.0000014 to 0.0000047 dB | 0.0003 to 0.001 dB |
| Noise and images next to a sine | -135 to -138 dB | -135 to -138 dB | -84 to -151 dB |
| Stop band, 48 to 44.1 kHz | -140.0 dB | -139.9 dB | -79.8 dB |
| Stop band, 96 to 48 kHz | -143.2 dB | -143.4 dB | -81.1 dB |
| Time, 44.1 to 48 kHz | 10.2 ms | 17.4 ms | |
| Time, 48 to 44.1 kHz | 8.8 ms | 16.5 ms | |
| Time, 96 to 48 kHz | 5.2 ms | 10.2 ms | |

## Files the Rust version shares

The peak cache, the folder list and the favorites keep their names, their place and their bytes. `daw/parity.sh media` proves it. The same script compares the audio with the Rust code, and `daw/parity.sh media-speed` the time.
