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

Matroska and WebM are not read.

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

## Speed

30 seconds of stereo audio on an Apple Silicon Mac, both languages in turn, the fastest run of each. Other work ran on the machine, so a difference of a few percent means nothing.

Rust stands for the code that Melorrhagia took over from FeatherDAW. The last commit with it is `43238920`.

| Part | Rust | Blood | Change |
|---|---|---|---|
| Decode WAV | 2.40 ms | 1.80 ms | -25 % |
| Decode FLAC | 13.02 ms | 9.30 ms | -29 % |
| Decode MP3 | 17.69 ms | 13.97 ms | -21 % |
| Decode Vorbis | 14.58 ms | 11.82 ms | -19 % |
| Decode Apple Lossless | 47.43 ms | 24.24 ms | -49 % |
| Decode AAC | 9.64 ms | 8.79 ms | -9 % |
| Decode WAV and resample to 48 kHz | 21.01 ms | 10.26 ms | -51 % |
| Peaks | 1.28 ms | 0.37 ms | -71 % |
| Loudness | 8.45 ms | 7.93 ms | -6 % |
| Stretch by 0.8 | 18.35 ms | 7.06 ms | -62 % |
| Stretch by 1.25 | 28.39 ms | 11.00 ms | -61 % |
| Pitch detection, mono | 65.34 ms | 37.45 ms | -43 % |
| Pitch rendering, mono | 79.70 ms | 65.37 ms | -18 % |
| Noise reduction | 16.26 ms | 14.71 ms | -10 % |
| Tones without hits | 920.42 ms | 140.66 ms | -85 % |
| Normalize | 0.43 ms | 0.42 ms | -2 % |
| 120 searches in 10,000 files | 23.31 ms | 9.88 ms | -58 % |

Noise reduction runs on one thread, where the Rust version took one for each channel. `media.edit` has no access to threads.

## Files of older versions

The peak cache, the folder list and the favorites keep their names, their place and their bytes. `daw/parity.sh media` proves it, and compares the audio with the frozen answers.
