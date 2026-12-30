# codec-aac

Reads AAC-LC and Apple Lossless audio. Samples are interleaved `f32` in WAVE channel order.

```blood
let song = m4a.decode(bytes, max_frames)?
let stream = adts.decode(other_bytes, max_frames)?
```

- `m4a` decodes MP4 files, whole or packet by packet with `m4a.open` and `Reader.next`.
- `adts` finds the packets of an `.aac` stream and decodes it.
- `mp4` finds the audio track of an MP4 or QuickTime file and lists where its packets are, also for codecs that other packages decode.
- `aac` and `alac` decode single packets.

## What it handles

| Part | Handled | Refused with `Unsupported` |
|---|---|---|
| MP4 | sample tables, 64 bit offsets, fragments, QuickTime sample entries of version 0 to 2 | compact sample sizes (`stz2`), encryption |
| AAC | the low complexity profile, 1024 sample frames, one or two channels, every tool of the profile | other profiles, more channels, 960 sample frames, channel layouts in the stream |
| ALAC | 16, 20, 24 and 32 bits, one to eight channels | |

These are the limits of symphonia 0.6.1, which the app uses today.

- **Encoder delay.** AAC encoders put about 2112 sample frames in front of the audio. symphonia keeps them, and so does this package. If the file has an edit list, `Reader.edit` says which part to play.
- **MP3 in MP4.** The sample entry `.mp3` of QuickTime and `mp4a` with the numbers 0x69 and 0x6b are read, and `media` hands their packets to the MP3 decoder. Two files ffmpeg wrote decode like in the Rust version, to 2e-7. The edit list is not applied in either.
- **HE-AAC.** A stream that announces spectral band replication in its settings is refused. If the replication is only in fill elements, the plain half of the band plays at the lower sample rate.
- **Damage.** A damaged packet adds nothing. The rest plays, and `fault` says why.
- **Limits.** Packets may not overlap, so the memory a file asks for is bounded by its size, and `max_frames` bounds the output.

Two places follow the standard where symphonia does not. symphonia scales pulse data without the band's factor, and applies it after the stereo tools. None of the files in the comparison shows a difference, so none of them seems to use pulses.

Noise substitution uses the seed and the generator of symphonia, so noisy bands match too. Noise shared by both channels (`ms_used` on a noise band) is drawn separately for each, as in symphonia.

## Sources

ISO/IEC 14496-3 for AAC, 14496-12 and 14496-14 for MP4, ISO/IEC 13818-7 for ADTS, and Apple's QuickTime File Format. The ALAC decoder follows Apple's description and reference decoder (Apache-2.0). `scripts/codecs/aac-tables.py` takes the numbers of the standard's codebook and band tables from the sources of symphonia (MPL-2.0). No code comes from there.

The files in the tests were made by Apple's `afconvert` from generated triangle waves.
