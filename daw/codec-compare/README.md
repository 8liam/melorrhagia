# codec-compare

Compares the Blood codecs with the crates the app uses. `scripts/codecs/compare.sh` makes the files, runs both sides and fails when a file is outside its limit. It takes about 20 seconds.

- Lossless formats have to give the same samples as symphonia.
- AAC and Vorbis may differ by less than -90 dB RMS. They differ by about -150 dB.
- Written Vorbis and WAV files have to be the same byte for byte as the ones of oxivorbis and hound.
- symphonia has to read the written FLAC files and find the same samples.

## Formats of the app

A user can open files with the extensions `wav`, `wave`, `aif`, `aiff`, `flac`, `mp3` and `ogg` in the browser, over MCP and in channel presets (`AUDIO_EXTENSIONS` in `crates/library/src/config.rs`). The analysis of a folder also takes `m4a` and `caf`. symphonia looks at the content and not at the name, so these are the formats behind the names:

| Container | Codecs | Blood package |
|---|---|---|
| WAV | PCM, floats, A-law, mu-law, Microsoft and IMA ADPCM | `codec-pcm` |
| AIFF, AIFC | PCM, floats, A-law, mu-law | `codec-pcm` |
| CAF | PCM, floats, A-law, mu-law, IMA ADPCM | `codec-pcm` |
| CAF | AAC, Apple Lossless | `codec-pcm` with `codec-aac` |
| CAF, Ogg, MP4 and its own | FLAC | `codec-flac` |
| Ogg | Vorbis | `codec-vorbis` |
| MP4 | AAC, Apple Lossless | `codec-aac` |
| ADTS | AAC, only under a wrong name | `codec-aac` |
| its own | MP3 | `codec-mp3` |

Not covered: MP3 inside CAF, MP4 or WAV, for which `codec-aac` and `codec-pcm` can list the packets of the first two, and Matroska files under a wrong name.

Exports are WAV with 16 and 24 bits and 32 bit floats, FLAC with 16 and 24 bits, Ogg Vorbis with the qualities -1 to 10, and MP3.
