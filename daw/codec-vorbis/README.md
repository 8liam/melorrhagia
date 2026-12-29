# codec-vorbis

Reads and writes Ogg Vorbis. Samples are interleaved `f32` in WAVE channel order.

```blood
let audio = vorbis.decode(bytes, max_frames)?
let file = vorbis.encode(audio.samples, audio.format, vorbis.Settings.new(6.0))?
```

`vorbis.Decoder` and `vorbis.Encoder` do the same in pieces of any size. The `ogg` namespace finds, checks and writes pages and can be used for other codecs in Ogg.

## Decoder

All of Vorbis I: floors 0 and 1, the three residue types, coupling, 1 to 255 channels and block sizes from 64 to 8192. The links of a chained stream are joined if they have the same rate and channel count. The start and end are trimmed by granule position.

- A page with a wrong checksum is skipped, and so is a damaged audio packet.
- A file that stops early gives the audio up to that point with `complete` set to false. symphonia returns an error for a file without a closing page and for a chained one.
- `max_frames` limits the memory a small file can ask for.

## Encoder

Variable bit rate, quality -1 to 10, for the rates and channel counts libvorbis has settings for: 8000 to 200000 Hz, stereo with coupling, 5.1 with a bass channel, and any other count without coupling. There is no managed bit rate, because the app does not offer one. For the same samples, vendor string and serial number the file has the same bytes as one from libvorbis 1.3.7.

## Not covered

- Comments are skipped when reading.
- No test file has a floor of type 0 or a residue of type 0, which no current encoder writes. Unit tests check both against the formulas of the standard, not against another decoder.

## Sources

The decoder follows the Vorbis I specification and RFC 3533. The encoder and the forward transforms follow libvorbis 1.3.7 (3-clause BSD, see `LICENSE-libvorbis`) by way of its Rust port oxivorbis 0.1.0 (Apache-2.0). `scripts/codecs/vorbis-tables.py` writes `encode/tables` from that port.

## Blood 0.0.26 notes

- A `const` struct cannot hold a slice (`view_escapes`). The tables therefore use arrays padded to one length.
- There is no way to embed a file. The 758 codebooks are Base64 text in three constants.
