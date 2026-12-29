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

## Speed

30 seconds of stereo audio on an Apple Silicon Mac, `daw/parity.sh media-speed` for both languages three times in turn, the fastest run of each. Other work ran on the machine.

| Part | Rust | Blood | Change |
|---|---|---|---|
| Decode WAV | 2.93 ms | 3.66 ms | +25 % |
| Decode FLAC | 13.27 ms | 22.49 ms | +69 % |
| Decode MP3 | 20.42 ms | 17.55 ms | -14 % |
| Decode Vorbis | 15.25 ms | 23.62 ms | +55 % |
| Decode Apple Lossless | 52.50 ms | 28.55 ms | -46 % |
| Decode AAC | 10.64 ms | 20.14 ms | +89 % |
| Decode WAV and resample to 48 kHz | 23.63 ms | 14.72 ms | -38 % |
| Peaks | 1.34 ms | 0.42 ms | -69 % |
| Loudness | 9.03 ms | 8.41 ms | -7 % |
| Stretch by 0.8 | 20.44 ms | 8.18 ms | -60 % |
| Stretch by 1.25 | 33.31 ms | 12.79 ms | -62 % |
| Pitch detection, mono | 68.37 ms | 51.49 ms | -25 % |
| Pitch rendering, mono | 90.92 ms | 98.14 ms | +8 % |
| Noise reduction | 18.98 ms | 24.48 ms | +29 % |
| Tones without hits | 1009.56 ms | 159.97 ms | -84 % |
| Normalize | 0.53 ms | 1.10 ms | +108 % |
| 120 searches in 10,000 files | 26.04 ms | 9.40 ms | -64 % |

What is slower, and why:

- FLAC, Vorbis and AAC spend their time in `daw/codec-flac`, `daw/codec-vorbis` and `daw/codec-aac`. Reading the file and taking the channels apart is the same as for WAV, which takes less than 4 ms in all. Making the codecs faster is work of its own.
- Noise reduction runs on one thread. Rust uses one for each channel. `media.edit` has no access to threads.
- WAV and normalizing differ by less than a millisecond. The likely reason is memory: `codec-pcm` fills its buffer with zeros first, and the measurement of normalizing includes a copy of the audio.

## Files the Rust version shares

The peak cache, the folder list and the favorites keep their names, their place and their bytes. `daw/parity.sh media` proves it. The same script compares the audio with the Rust code, and `daw/parity.sh media-speed` the time.
