# What this package is made of

Melorrhagia is under the MIT licence, see `LICENSE`. It is a fork of FeatherDAW.

| Part | Licence | Text |
| --- | --- | --- |
| Sample packs | CC0 1.0 | `LICENSE.txt` in the folder `packs` |
| Runtime, standard library and packages of [Blood](https://github.com/anomalyco/blood) 0.0.26, among them `ui`, which Melorrhagia changed | MIT | `Blood-LICENSE.txt` |
| What Blood takes from others | several | `Blood-THIRD-PARTY-NOTICES.md`, `Blood-UNICODE-LICENSE.txt` |
| Vorbis encoder and transforms, after [libvorbis](https://xiph.org/vorbis/) 1.3.7 by way of oxivorbis 0.1.0 | BSD 3-Clause, Apache 2.0 | `libvorbis.txt`, `Apache-2.0.txt`. Copyright 2026 Erik Möller and oxivorbis contributors. This product includes software developed by the Xiph.Org Foundation |
| Two MP3 tables, from [rusty_mp3](https://crates.io/crates/rusty_mp3) 1.2.5 | Apache 2.0 | `Apache-2.0.txt`. Copyright 2026 Mata Network |
| ALAC decoder, after [Apple's reference decoder](https://github.com/macosforge/alac) | Apache 2.0 | `Apache-2.0.txt`. Copyright (c) 2011 Apple Inc. |
| Order of the steps in the analysis transform, after [RustFFT](https://github.com/ejmahler/RustFFT) and [RealFFT](https://github.com/HEnquist/realfft) | MIT | below |
| Layouts of the [CLAP](https://github.com/free-audio/clap) headers | MIT | below |
| Layouts of the [VST3](https://github.com/steinbergmedia/vst3_pluginterfaces) interfaces | MIT | below |
| wgpu-native 29.0.1.1, on Linux only | several | `wgpu-native.txt` |

VST is a trademark of Steinberg Media Technologies GmbH. Audio Units, macOS and Metal are trademarks of Apple Inc.

## MIT licence

For RustFFT, RealFFT, CLAP and the VST3 interfaces:

    Copyright (c) 2015 The RustFFT Developers
    Copyright (c) 2020 Henrik Enquist and RealFFT contributors
    Copyright (c) 2021 Alexandre BIQUE
    Copyright (c) 2026, Steinberg Media Technologies GmbH

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
