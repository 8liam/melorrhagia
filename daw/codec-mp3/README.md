# mp3

Reads and writes MPEG Layer III files in memory. Samples are planar `f32`, with full scale at -1 to 1. The package asks for no host access, so the caller owns file I/O.

```blood
let audio = mp3.decode(file)?
let smaller = mp3.encode(audio, 192)?
```

| Call | What it does |
|---|---|
| `mp3.probe(file)` | Format, length and gapless trim, without decoding |
| `mp3.decode(file)` | The whole file, one buffer per channel |
| `mp3.Decoder` | `feed` bytes in pieces of any size, call `next_frame` until `.None`, read `samples(channel)` |
| `mp3.encode(audio, kbps)` | A whole file at a constant bitrate |
| `mp3.Encoder` | `feed` audio in pieces, `take` finished bytes, `finish`, then write `first_frame` over the start |
| `mp3.bitrates(sample_rate)` | The bitrates a sample rate can have |

## Decoder

MPEG 1, 2 and 2.5 at all nine sample rates; constant, variable and free format bitrates; mono, stereo, dual channel, and joint stereo with mid/side and intensity coding. ID3v2 tags are skipped. `decode` and `probe` also cut off ID3v1 and APE tags, which a `Decoder` cannot see coming.

- The delay and padding from a LAME, Lavf or Lavc tag are trimmed as symphonia trims them. A tag with a wrong checksum is not trusted.
- A broken frame is left out and decoding goes on with the next. `NoAudio` is the only error `decode` gives.
- When the first frames point back at data that was cut off, those granules are silent.

It differs from symphonia 0.6.1 in five places:

- A file without a tag is not cut to a length estimated from its first frames, because the estimate can remove real audio.
- Mixed blocks follow the standard. symphonia leaves lines 30 to 35 of them unscaled, so `compare.sh` checks these files against the decoder in rusty_mp3.
- Free format works. symphonia refuses it.
- Joint stereo frames may have different block types in their two channels. symphonia drops those frames.
- In MPEG 2 intensity stereo, the highest position of each field width means "not intensity coded", as the standard says. symphonia only takes 31 that way.

## Encoder

Constant bitrate, at the legal bitrate nearest to the one asked for: 32 to 320 kbps for 32 kHz and up, 8 to 160 kbps below. These are the options `studio-media` offers. A sample rate that MP3 does not have fails with `InvalidInput`, and so does a sample that is not finite. Samples past 8 times full scale are cut to it.

A frame goes through these steps:

1. The filterbank, with short windows around onsets. Both channels always use the same window, because symphonia needs that.
2. A masking model on a 1024 point spectrum, which gives the noise each band can hide.
3. Mid/side or left/right, whichever is estimated to take fewer bits.
4. One search for the offset that fits the noise of all bands to the bitrate. The bit reservoir evens out what frames need.
5. The cheapest split into Huffman regions and the cheapest table for each.

The information frame names the encoder `LAMEblood`. Players, symphonia among them, only trust the gapless fields when the name starts with `LAME`.

There is a lowpass at 17 kHz for 64 kbps per channel, 18 kHz for 80 and 19 kHz for 96. Above that it is at 20.5 kHz.

There is no variable bitrate, no intensity stereo and no mixed blocks in what it writes.

## Numbers

`./compare.sh` makes the test files, runs both sides and prints everything below. It fails when a decoded file is off by more than -90 dBFS RMS. It needs the Rust workspace, and takes about 20 seconds after the build.

Measured on an Apple Silicon Mac that was busy with other work, on 30 December 2026. Times are for 30 seconds of 44.1 kHz stereo at 192 kbps and are the best of 80 runs, with the two sides taking turns. The Rust times are for `studio-media` in the release profile and include reading or writing the file.

| | This package | Rust | Rust code |
|---|---|---|---|
| Decode | 17.4 ms | 19.0 ms | symphonia 0.6.1 |
| Encode | 45.8 ms | 118.9 ms | rusty_mp3 1.2.5 |

Over the 61 decoded files the largest RMS difference from the reference is -140.4 dBFS and the largest peak difference is -114.1 dBFS. The files cover nine sample rates, mono and stereo, five bitrates, and copies with changed stereo modes, block types and gains.

Signal-to-noise ratio in dB of files with the same bitrate, decoded by symphonia. Each cell is this package, then rusty_mp3.

| Signal, kbps | < 200 Hz | 200-500 | 0.5-1k | 1-2k | 2-4k | 4-8k | 8-12k | 12-16k | 16-20k |
|---|---|---|---|---|---|---|---|---|---|
| Music 128 | 36.7 / 37.4 | 22.5 / 22.4 | 20.7 / 20.9 | 15.5 / 14.0 | 10.7 / 7.1 | 6.4 / 2.4 | 6.0 / 3.4 | 6.0 / 4.9 | 0.4 / 5.8 |
| Music 192 | 43.4 / 41.1 | 28.7 / 26.3 | 27.4 / 24.9 | 22.0 / 18.1 | 17.0 / 10.6 | 12.4 / 6.6 | 12.4 / 8.0 | 12.7 / 9.2 | 3.8 / 9.8 |
| Music 320 | 53.5 / 49.0 | 39.1 / 33.9 | 37.1 / 32.6 | 31.5 / 25.6 | 26.7 / 18.3 | 21.6 / 14.3 | 22.0 / 15.4 | 22.2 / 16.5 | 13.8 / 17.2 |
| Clicks 128 | 12.2 / 7.4 | 8.4 / 7.9 | 8.6 / 7.6 | 6.3 / 6.9 | 7.0 / 6.1 | 6.6 / 5.9 | 6.3 / 5.8 | 6.3 / 5.6 | 0.8 / 5.7 |
| Clicks 192 | 18.8 / 12.3 | 19.4 / 12.8 | 16.6 / 12.7 | 13.3 / 11.6 | 12.1 / 10.6 | 11.1 / 10.5 | 11.6 / 10.3 | 11.1 / 10.5 | 4.7 / 10.3 |
| Clicks 320 | 29.9 / 19.8 | 27.5 / 21.0 | 25.8 / 20.0 | 23.3 / 19.1 | 22.4 / 18.2 | 22.9 / 18.0 | 22.2 / 17.7 | 22.2 / 17.6 | 18.7 / 17.7 |
| Noise 128 | 37.5 / 6.8 | 28.6 / 6.5 | 19.9 / 6.2 | 12.7 / 5.7 | 6.9 / 5.1 | 4.9 / 4.8 | 4.4 / 4.3 | 4.2 / 4.3 | 0.7 / 4.2 |
| Noise 192 | 41.5 / 10.6 | 32.8 / 10.5 | 23.8 / 10.4 | 16.6 / 10.2 | 10.9 / 10.0 | 9.0 / 9.8 | 8.6 / 9.7 | 8.4 / 9.6 | 4.4 / 9.6 |
| Noise 320 | 48.7 / 19.2 | 39.9 / 18.9 | 31.2 / 18.7 | 23.9 / 18.1 | 18.1 / 17.4 | 16.2 / 17.1 | 15.7 / 16.6 | 15.6 / 16.5 | 15.4 / 16.4 |

rusty_mp3 is ahead above 16 kHz, where it has no lowpass and this encoder spends little. On white noise from 192 kbps it is also ahead by up to 1.2 dB above 4 kHz. All signals are synthetic. Nobody has compared the two by ear yet.

## Sources

The code follows ISO/IEC 11172-3 and 13818-3. Table 3-B.7 (Huffman codes, `codebooks.blood`) and table 3-B.3 (window, `window.blood`) were taken as numbers from [rusty_mp3](https://crates.io/crates/rusty_mp3) 1.2.5, which is under Apache-2.0. A script checked that every code table is complete and free of prefixes, and that the window has the standard's symmetry. The bark scale is Traunmueller's (1990) and the threshold in quiet is Terhardt's (1979).

symphonia (MPL-2.0) was read to learn how it treats tags, damaged frames and gapless trims. No code comes from it. Nothing here comes from LAME, mpg123 or ffmpeg.

`golden_data.blood` is printed by `cargo run -p studio-media --example mp3_reference -- golden FOLDER`.

## Blood 0.0.26 notes

No compiler bug turned up. These cost time:

- A method on a private type is only visible in its own file, even when it is `pub`. Other files of the package get "no method". Free `priv fn`s work.

  ```blood
  // a.blood
  priv struct Box { x: u64 }
  pub fn Box.twice(b: Box) -> u64 { b.x * 2 }
  // b.blood
  priv fn four() -> u64 { Box { x: 2 }.twice() }
  ```

- `let part = mut lines[a..b]` is refused. Pass `mut lines[a..b]` straight to the call. Two mutable slices of one `Vec` cannot go to the same call, so stereo works on one slice that holds both channels.
- `buf.copy_from_slice` grows the length but never the capacity. Call `reserve` first.
- Integers have no `.min` or `.max`. Use `std.num.min(a, b)`.
- `region`, `recur` and `test` are keywords.
- `std.simd.f32x8.to_i32` converts lane by lane. Adding 2^23 and masking the bits is a vector operation.
- A dependency by path needs a workspace around both packages. `compare.sh` makes a temporary one.
- Every checkout path gets its own folder in `~/.cache/blood`, and nothing removes it. Pass `--db` for throwaway builds.
