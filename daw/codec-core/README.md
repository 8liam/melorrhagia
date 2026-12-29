# codec-core

What the audio codec packages share.

- `codec` has the error type and the decoded audio that codec-aac, codec-pcm and codec-flac return, and measures ID3 tags in front of a file. codec-vorbis is older and has types of its own.
- `bits` reads packets most significant bit first. It gives zeros past the end, and the caller checks once after the last read.
- `mdct` is the forward and inverse MDCT for block sizes from 64 to 8192.

## Sources

`mdct` follows libvorbis 1.3.7 `lib/mdct.c` (3-clause BSD, see `LICENSE-libvorbis`) step by step, because the Vorbis encoder has to round as libvorbis does. The AAC decoder uses the same transform.
