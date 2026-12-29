# codec-pcm

Reads WAV, AIFF, AIFC and CAF files, and writes WAV. Samples are interleaved `f32` in the order of the file.

```blood
let song = wav.decode(bytes, max_frames)?
let file = wav.encode(samples, wav.Format { sample_rate: 48000, channels: 2, depth: .TwentyFour })?
```

- `wav`, `aiff` and `caf` each have `open`, which finds the samples, and `decode`, which reads all of them.
- `pcm.Stream.next` reads an opened file piece by piece.
- `wav.header` and `wav.pack` write a file while it is rendered.
- `pcm.read_track` reads the plain samples that `codec-aac` finds in an MP4 file.

## What it handles

| Container | Samples |
|---|---|
| WAV, RF64, BW64 | 8, 16, 24 and 32 bits, 32 and 64 bit floats, A-law, mu-law, Microsoft and IMA ADPCM, short and extensible headers |
| AIFF, AIFC | 8, 16, 24 and 32 bits, 32 and 64 bit floats, both byte orders, A-law, mu-law, IMA ADPCM |
| CAF | the same as AIFC, and AAC and Apple Lossless through `codec-aac` |
| WAV, writing | 16 and 24 bits and 32 bit floats, up to 4 GB |

FLAC and MP3 in a CAF file come out of `caf.open` as a list of packets. `codec-flac` takes the FLAC ones.

- **Wrong sizes.** A data chunk with the size 0 or `0xffffffff` in a file that was never finished reaches to the end. A size past the end gives what is there, and `fault` says `Truncated`.
- **Damage.** An ADPCM block with a bad start is left out, and `fault` says `Malformed`.
- **symphonia.** All files in the comparison that symphonia 0.6.1 opens give the same bits here. It refuses mu-law and A-law WAV files with a 16 byte format chunk, 8 bit and mu-law or A-law CAF files, and IMA ADPCM in AIFC files as `afconvert` writes them. This package reads them.
- **Written files.** They have the same bytes as the ones of hound 3.5.1.

`pkg/audio` of Blood has a WAV module too. It lacks AIFF, CAF, ADPCM and repairs for wrong sizes, so this package has its own.

## Missing

- Loop points, names and other metadata.
- WAV files over 4 GB can be read and not written.
- MACE and other old AIFC compressions.

## Sources

ITU-T G.711, the RIFF/WAVE and ADPCM descriptions of Microsoft and the IMA, EBU Tech 3306 for RF64, and Apple's AIFF-C and Core Audio Format specifications.
