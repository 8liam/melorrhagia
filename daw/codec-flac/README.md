# codec-flac

Reads FLAC audio from its own files, Ogg, MP4 and CAF, and writes FLAC files. The namespace is `flac_file`, since `flac` is a package that comes with Blood. Samples are interleaved `f32` in WAVE channel order.

```blood
let song = flac_file.decode(bytes, max_frames)?
let file = flac_file.encode(samples, flac_file.Format { sample_rate: 48000, channels: 2, bits: 24 })?
```

`flac_file.open` and `Reader.next` read a file frame by frame.

## What it handles

- **Reading.** 4 to 32 bits, one to eight channels, every kind of subframe, fixed and variable block sizes. A tag in front of the file is skipped.
- **Damage.** A frame with a wrong checksum is left out and the reader looks for the next one. `fault` says that something is missing.
- **Writing.** 8 to 24 bits, one to eight channels, blocks of 4096 sample frames, stereo in the smallest of four layouts, fixed predictors and linear ones up to order 12.

The app exports 16 and 24 bits, as the Rust version does.

Each file carries the MD5 of its samples, the same one flacenc writes for them. The Rust version writes no tags, and flacenc stops at 24 bits, so neither is here.

## Missing

- The checksum of all the samples (MD5) is written and not checked. symphonia does not check it by default either.
- Tags, pictures, cue sheets and the seek table are skipped.
- Streams that change rate, depth or channel count on the way stop being read at the change.
- Writing tags or 32 bits, and writing while rendering. The app encodes finished audio.

## Why not `pkg/flac`

Blood 0.0.26 comes with a FLAC package. A check against symphonia 0.6.1 and flacenc 0.5.1 gave this:

| Case | Result |
|---|---|
| reading 16 bit files of flacenc, 16 and 24 bit files of Apple, 5.1 | right |
| writing 16, 20, 24 and 32 bits with 1, 2, 6 and 8 channels | right |
| reading the 24 bit files the app exports today through flacenc | the whole file is refused as `Malformed` |
| one damaged frame, a cut file, a wrong count of samples | the whole file is refused |
| a tag in front, FLAC in Ogg, MP4 or CAF, samples as `f32` | not there |

It would also have to be downloaded, since only the sources of `std` come with the compiler.

## Differences from the Rust side

- At 24 bits flacenc can blow up a single frame to hundreds of megabytes. One second of the test music takes 471 MB, where this package writes 160 KB. symphonia loses that frame of 4096 samples. This package reads all of it.
- symphonia gets stereo files of 32 bits wrong, where the difference of the channels needs 33 bits. ffmpeg and this package agree on them.

## Sources

RFC 9639. The search for a predictor is the textbook one of Levinson and Durbin. No code comes from another project.
