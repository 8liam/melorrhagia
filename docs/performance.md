# Performance

Rules for code that runs in the audio callback or in a frame of the window, each with the measurement behind it. [interface.md](interface.md#speed) has the rules for drawing.

Measure first, change one thing, measure again the same way. All numbers here are from Apple Silicon Macs that had other work to do, with Blood 0.0.26 and release builds.

## How to measure

- A function: write `pub fn bench_name(mut b: std.perf.Bencher) -> u64` and run `blood bench FOLDER` with the folder of the package. `daw/plugin/dsp/fft_tests.blood` has an example.
- The window: `melorrhagia --bench SONG.osp` prints frame times, `--bench-panels` and `--bench-clips` those of single panels. [daw/app/README.md](../daw/app/README.md#build-and-run) has the arguments.
- Steps in between: `std.perf.now_ns()`.

Let the old and the new program take turns, and keep the fastest of many runs. Then other work on the machine does little harm. Defaults hide slow paths, so measure other settings of a processor as well.

## Fast loops

**A shared helper gets its speed fixes in `dsp`, not in a second copy.** Look there before you write a loop, and when a helper is too slow for you, make that one faster and measure the processors that use it. Two jobs once tuned the decibels, `tanh` and the sine apart from each other, and the copies had to be measured and joined again.

The numbers are nanoseconds per frame on an Apple M6, before and after that change alone.

| Rule | Measured on | Before | After |
|---|---|---:|---:|
| Copy state that moves with every frame to locals before the loop, and back after it | synth | 23.8 | 15.1 |
| Take maths from `dsp`, not from `std` | `kit.voices` | 47.5 | 33.0 |
| Work a chunk of 32 frames at a time, one step for all of them before the next | delay, everything on | 46.7 | 24.7 |
| Ask once for a chunk whether a step can be left out | compressor under its threshold | 6.3 | 3.6 |
| Leave no call in the loop, not even on a path that never runs | compressor | 6.5 | 5.9 |
| Call a closure in one place only, and pass lengths as constants | soft clipper | 22.3 | 16.7 |
| Mark small helpers `@inline(always)`, and keep the chain of them short | allpass | 6.8 | 6.1 |
| Build with `--lto thin` | allpass | 5.4 | 4.0 |
| Do not read a small array as a whole right after writing its elements | band engine | 73.5 | 63.5 |
| Keep a list of the routes in use, and write each new value into its place at once. Hex FM looked at 36 routes per frame and copied two arrays right after writing them | Hex FM | 138.4 | 58.4 |
| Do not make one frame wait for the one before it | oversampler | 71.5 | 39.0 |
| Give loops slices, not a `Vec` inside a `mut` struct | pitch detector | 102.7 | 84.8 |
| Write wide sums with `std.simd` | oversampler | 39.5 | 31.8 |
| Take the jumps out of a loop, or the compiler finds no vectors in it. `f64.clamp` with bounds it does not know, a test for infinity and an array it cannot prove long enough are jumps | soft clipper, no oversampling | 5.0 | 3.3 |
| Run the left and the right channel in one vector, `dsp.StereoBiquad` and `kit.StereoFilterState` | distortion | 24.5 | 15.3 |
| Let loops that wait for their last frame share one loop: levels and gains, three phases, the ladders of two voices | Stack | 126.8 | 96.3 |
| Look for a shorter algorithm before you tune the loop. Here `dsp.Cosine`, for signals that are even, with slices and `fma` | formant warp | 352.5 | 156.5 |
| Leave out the work whose input is zero or whose result nobody reads, and give the compiler ranges it can prove | formant warp | 141.8 | 93.9 |
| Put the left and the right channel into the lanes of one vector when they run the same filters | band engine | 59.2 | 46.9 |
| Let the next frame follow one stage behind through a long row of stages that wait for each other, and hand it the state in a register | Spring, 120 stages | 155.5 | 103.6 |
| Remember which segment of a curve was read last, and search only when the phase has left it | Shift, everything high | 27.8 | 18.9 |

The codecs follow the same rules, and their output kept every bit. These numbers are milliseconds for a file of 33 seconds in stereo, so 1 ms is 0.7 ns per frame:

| Rule | Measured on | Before | After |
|---|---|---:|---:|
| Turn a filter around when each output waits for the one before it: add every new sample to the sums of the next outputs | FLAC predictor | 10.5 | 3.7 |
| Copy a bit reader to a local, and hand a function that is not inlined a second copy | FLAC codewords | 12.8 | 9.3 |
| The same, and add each codebook vector as two slices of one length | Vorbis residue | 8.2 | 6.5 |
| Work on each channel alone, and weave the channels together at the end | AAC file | 13.8 | 12.1 |
| Put all that the next lookup waits for into the table entry, here the number of sign bits | AAC file | 12.1 | 10.6 |
| Take three or four codewords from one look at the bits. Only the first one waits for the data, the others for a shift | FLAC file | 13.7 | 9.3 |
| The same for residue vectors, and draw a line with one fixed point sum instead of an error that is compared in every step | Vorbis file | 15.7 | 11.8 |
| Keep what the lines become in the codebook, not the numbers they are sent as, and make one loop of the window and the overlap | AAC file | 12.1 | 10.5 |
| Read two codewords from one look at the bits | AAC file | 8.9 | 8.3 |
| Give a zero no sign with a mask instead of a branch, turn rows into columns in vectors, and add up two window sums side by side | MP3 file | 16.6 | 13.2 |

**Chunks.** A smoothed value, an envelope or an all-pass stage waits for the frame before. Sines, decibels and `tanh` do not. Put the steps in loops of their own over 32 frames, with arrays between them. With several pieces of maths in one loop the compiler runs out of registers and builds their 64-bit factors again in every frame, about 40 instructions for one `tanh`. Loops of their own took the phaser from 34 to 21 ns. `dsp` has the usual steps for an array or a block:

| Step | Function |
|---|---|
| Levels to decibels, decibels to gains | `dsp.levels_to_db`, `dsp.gains_to_lin` |
| `tanh` of samples | `dsp.tanhs` |
| A smoothed gain, a smoothed dry and wet mix | `SmoothedParam.scale_from`, `SmoothedParam.blend` |
| Phases of low-frequency oscillators to sines | `dsp.sines`. Step the phases in one loop before it |
| The peak of a block | `dsp.loudest` |
| A delay line at one delay | `DelayLine.run`. For one frame, `DelayLine.delayed` does a push and a read with one look at the buffer |
| An all-pass stage | `Allpass.run` |

A feedback path can run in chunks too, as long as a chunk is no longer than the shortest delay in it. `Delay.render` does that.

[The kick](../daw/plugin/kick/voice.blood) is a short example of an instrument in chunks: one loop for the envelopes and the noise, one for the pitch, one for the phase, and one for the sine and `tanh`. That took it from 22.0 to 6.0 ns. Four things to know about voices:

- A voice can end within a chunk. Let the envelope loop count the frames that sound and the other loops stop there, or the phase and the noise run on after the end.
- Keep the order within a frame. A loop that stores an envelope before it falls is one frame late. That put the drums at -72 dBFS, and no unit test noticed.
- `kit.fill_wave` writes a band-limited wave for an array of phases. Noise is not in it, because copies that share one generator have to draw from it frame by frame.
- A sequencer that starts notes between frames cuts the chunk: render up to the frame of the move, then make the move.

**Steps that can be off.** Run such a stage over the whole block and ask once whether it is on, as `stereo` does. A level under `dsp.quiet_below(threshold, knee)` needs no decibels at all, which took 48 % off the maximizer at rest. A slow path in a loop over frames makes it give up its registers, even when it never runs. If it cannot leave the loop, make it a call with `@inline(never)`.

**Maths.** `dsp.sin`, `sin_cos`, `tan`, `tanh`, `exp2`, `log2` and `pow` use a table and `std.f64.fma`. They stay within a few units in the last place of an `f64`, so nearly every `f32` made from one is the same as before. Each names the range it takes. `dsp.db_to_lin` and `dsp.lin_to_db` work the same way. For `f32` there are `dsp.tanh_near`, `dsp.sine_near` and `dsp.sin_cos_near`, which give the `f32` of `std`. Nanoseconds per call in a loop, where the loop itself takes 0.55:

| | `std.f64` | Apple's library | `dsp` |
|---|---:|---:|---:|
| sin | 2.8 | 1.5 | 1.5 |
| tan | 7.0 | 2.3 | 1.8 |
| tanh | 8.5 | 2.4 | 1.2 |
| exp2 | 3.2 | 1.5 | 1.3 |
| pow | 8.0 | 4.5 | 2.4 |

`std.f64.fma` is one instruction. A multiplication and an addition are two, and the second waits for the first. It rounds once, so use it only where the result is rounded to an `f32` anyway.

**Calls.** `f32.max` and `f32.min` order NaNs and signed zeros, which takes three branches: 2.5 ns against 0.5 for `dsp.larger`. Use `dsp.louder(left, right)` for the level of a frame. `std.num.clamp` checks its bounds and calls a function when they are wrong. A call that never happens still costs, because the compiler keeps the registers free for it and loads every constant again in each frame. Write two compares. `f32.clamp` is fine.

**Inlining.** `@inline` is a hint. `@inline(always)` is a promise only for a function that the loop calls directly. The compiler gives all chains of such functions in one part of the program a common budget, and past it calls them without a word: the band engine made 24 calls of `Biquad.process` per frame although every function on the way was marked. So force the small functions at the bottom, and leave a big one that runs once per frame (`BandSplitter.split`) unmarked. Forcing everything made the soft clipper slower, 16.7 to 21.3 ns, because it used up the budget. Thin link-time optimisation inlines after that step and brought it back to 17.4. `scripts/package-blood.sh` and the speed tests build with it. Without it the Pitch Shifter takes 15.6 ns instead of 7.3 and the Wavetable 46.8 instead of 35.4. Linux needs `ld.lld` for it. It is not free: the Ducker went from 2.9 to 3.9 ns. `otool -tV PROGRAM` shows each call that is left, if the program is built with `--symbols`.

**Waiting.** The processor hands a load the value of a write that has not reached the cache yet, but not when one load covers several writes, or a write and older memory. It then waits, and for how long depends on where the data happens to lie. `let heard = split` on a `[f32; 5]` that was filled one by one costs 10 ns. In the oversampler the newest sample was written alone and then loaded together with three older ones. The same program took from 32 to 113 ns, depending on the length of its command line. Now the first vector is made from the sample itself, and the time stays between 25 and 31 ns. When a number moves from run to run, look for this first. The Sampler took from 11.9 to 17.3 ns in one program, by the length of its environment, until it read, filtered and mixed 32 frames at a time: 9.8 ns every time. The Ducker took 2.9 ns alone and 3.9 after other processors, until its gains no longer waited for writes to the output.

A sum that needs the result of the last frame should not share a vector with one that does not: then no two frames can overlap. The compiler may put them in one by itself when two lines have the same shape. In the voice of the synth it packed both states of the filter and moved them in and out of the vector in every frame, 15.7 ns. Written as `fma(2.0, x, -y)`, which gives the same bits as `2.0 * x - y`, one state no longer looks like the other: 12.3 ns.

**Vectors.** The compiler does not reorder additions, and neither may you when the output has to be bit equal. Two sums that use the same factors can still run side by side in one vector, and so can the multiplications of one sum. A meter needs no equal bits, so `Meter.record` sums in four lanes: 0.7 ns less for every effect.

**Loops of their own can lose.** A filter with feedback waits for its own last frame, so a loop with nothing else in it leaves the processor idle. Give it a second filter or the oscillators to do meanwhile. Both ladders in one loop made Stack with two ladders about a fifth faster: see `climb_two` in [Stack's filter](../daw/plugin/stack/filter.blood) and `run_ladders` in [Xenology's](../daw/plugin/xenology/filter.blood). The left and the right channel of one ladder fit in a `simd<f64, 2>`. The defaults did not show any of this, the `choices` cases did.

**Scratch arrays.** Clearing 1 KB in every control tick of 16 frames cost Xenology 6 of 45 ns. Make such arrays once for a block and hand them down.

**Straight saws.** A saw needs its smoothing only next to the wrap. Where a whole control tick lies clear of it, one test before the loop replaces two in every frame. A hyper saw is seven or nine such ramps: `ramp` in [Stack's voice](../daw/plugin/stack/voice.blood).

**Lanes.** A transform that must keep its bits can still run in vectors: the same operations in the same order, four at a time. `codec-core/mdct` does so and went from 2.4 to 1.2 µs for 2048 samples. Passes with a stride read their turns from a table that lies in the order of use, and blocks of fixed size run four at once, one in each lane. Compare a hash of the output with the old one for every size.

**Rows.** A step of a transform that indexes one long slice with `from + 2 * part + q` checks the range of every value, 16 times in a radix 4 step. Cut the slice into rows of the length of the loop first and hand them to a function that is always inlined. That took the noise reduction of `media.edit` from 26.6 to 19.9 ms on one thread. `load_slice(x, at)` and `store_slice(v, x, at)` check their place in a way that the compiler cannot prove away, also when the length is known. `x[at..at + 2]` with a place of 0 can be proven. `load` and `store` in `dsp/fft.blood` do that, and it halved the instructions of a radix 4 step.

**Lengths as constants.** `media.signal.Spectra` reads and writes sixteen rows at once, and the range checks took more instructions than the sums. Its loops are inlined twice: once with the usual length of 2048 as a constant, where the compiler proves every range, and once for any other. One round of four bins went from 209 to 88 instructions. Together with a window that is applied while rows become lanes, and the last two steps of the transform in one loop, noise reduction went from 17.5 to 14.7 ms.

**Sums that keep their order.** The pitch renderer adds 28 samples for each frame, one after the other, because another order would round differently. Four frames next to each other in the lanes of one vector wait together: `Sinc.read_four` in [sinc.blood](../daw/media/pitch/sinc.blood).

**A slow function that must keep its bits.** The fades of the same renderer need the cosine of `std`, rounded to an `f32`. A short series runs in vectors and is off by less than a known error. Where both ends of that interval round to the same `f32`, the result is certain, and only the few others call `std`. See `Grain.fade` in [psola.blood](../daw/media/pitch/psola.blood). Both changes and four lags at a time in the search for the periods took the pitch render from 87.6 to 65.4 ms.

**Transforms.** Take `dsp.RealFft` for `f32` audio: 1.6 µs there and back for 1,024 samples. `dsp.Fft` counts in `f64`. It stays for sums whose parts nearly cancel, such as Tideline in linear phase, which would lose 3 dB of its null test with the other one.

### What only the compiler can fix

Seen with Blood 0.0.26. `--opt 3` and `BLOOD_CPU=native` changed nothing.

1. `@inline(always)` is dropped without a warning once the chains below depth one exceed 768 weighted operations in a part of the program (`DIRECT_SHARD_AI_CHAIN_MAX_WOPS`). A small program never gets there. To see it, build with `--emit ir` and look for a `declare` of a function that is marked:

   ```sh
   blood build app --release --emit ir -o target/ir
   grep -h '^declare.*blood$dsp_dsp' target/ir/*.ll
   ```

2. A closure that an inlined function calls in two places is refused with `block_expand`, and without `@inline` it is called through a pointer:

   ```blood
   @inline
   fn twice(x: f32, shape: f32 -> f32) -> f32 { shape(x) + shape(-x) }
   ```

3. `std.f64.tan`, `tanh`, `exp2`, `pow` and `sin` take between 1.8 and 3.5 times as long as Apple's, see the table above. Minimal case: `for n in 0..1000u64 { sum += (n.to_f64() * 0.0015).tanh() }`.

4. `f32.max` in a loop is five times slower than a compare: `for x in samples { most = most.max(x) }` takes 2.5 ns per sample, `if x > most { most = x }` 0.5.

5. A mutable part of a slice cannot get a name. `let out = left[0..n]` and then `out[i] = 0.0` is refused with `cannot_mutate_immutable_borrow`, so a loop with a known length has to become a function that takes `mut left[0..n]`.

### What instances may cost

The interface thread makes processors, so a second one should be almost free. [What instances share](writing-blood.md#what-instances-share) brought the second Wavetable from 25 ms to 0.02 and ten of them from 157 MB to 18.

The first instance was slow for the same reasons each time: a loop over a `Vec` with a check for each value, `f32.max` for a peak, and work done twice. The first Sampler went from 3.4 to 1.5 ms.

### Reading and writing JSON

Project files are indented text with the same few names thousands of times. Microseconds for 100 objects with four whole numbers each, or milliseconds for a file:

| Rule | Measured on | Before | After |
|---|---|---:|---:|
| Compare eight bytes at a time with spaces, and take the comma, the indentation, the name and the colon of a field in one step | indented objects | 8.0 µs | 5.3 µs |
| The same | project with 4,000 clips | 1.06 ms | 0.81 ms |
| Write a field name with its quotes and colon in one piece, made when the program is built | answer with all of `black-ice` | 51 µs | 42 µs |

Whatever is unusual, such as an escape in a name or a float with 19 digits, goes back to the slower general reader. It also words the errors.

## What it costs today

One processor with its defaults, in nanoseconds for each stereo frame. A frame at 48 kHz lasts 20,833 ns.

| Processor | ns per frame | Processor | ns per frame |
|---|---:|---|---:|
| Atlas, four notes | 33.4 | Pitch Shifter | 7.2 |
| Bass Drum, struck | 6.0 | Plate | 26.1 |
| Bellwood, four struck | 25.4 | Prism, four notes | 62.9 |
| Chorus | 9.1 | Reelcut | 10.4 |
| Compressor | 5.2 | Reverb | 17.5 |
| Convolver | 44.7 | Rotary | 19.6 |
| Crusher | 1.5 | Sampler, four struck | 9.8 |
| De-esser | 10.9 | Shift | 8.3 |
| Delay | 2.4 | Shimmer | 66.4 |
| Descant | 166.9 | Slackline | 4.7 |
| Distortion | 15.3 | Soft Clipper | 16.2 |
| Doubler | 10.5 | Spectrum, Visualizer | 2.0 |
| Drawbar, four notes | 41.8 | Spring | 103.6 |
| Drum Pads, four struck | 10.7 | Stack, four notes | 96.3 |
| Drum Synth, four struck | 21.0 | Step Bass | 24.6 |
| Ducker | 2.8 | Stereo | 0.9 |
| Dust Deck | 39.2 | Strand, four struck | 23.1 |
| Equalizer | 10.0 | Synth, four notes | 11.9 |
| Filament | 76.1 | Tape | 23.9 |
| Filter | 5.6 | Thump, struck | 9.6 |
| Flanger | 6.0 | Tideline | 2.1 |
| Floorline | 35.2 | Tines, four struck | 75.9 |
| FM, four notes | 19.9 | Transient | 9.1 |
| Formant Shifter | 19.2 | Tremolo | 5.2 |
| Gate | 2.9 | Tri Osc, four notes | 48.1 |
| Grain Cloud, four notes | 45.2 | Trisquash | 26.9 |
| Grain Haze, four notes | 12.8 | Tuner | 17.9 |
| Grit | 20.2 | Undertow | 28.8 |
| Hex FM, four notes | 58.4 | Vocal Rider | 4.7 |
| Limiter | 5.7 | Vocoder | 52.4 |
| Loop Slicer, four slices | 11.4 | Waveshaper | 15.7 |
| Maximizer | 37.5 | Wavetable, four notes | 35.5 |
| Multiband | 34.6 | Weave | 1.3 |
| Phaser | 13.1 | Weave Synth, four notes | 13.8 |
| Pitch Corrector | 132.8 | Xenology, four notes | 39.4 |

Whole songs, rendered in callbacks of 64 frames, which last 1,333 µs. The callback columns are µs.

| Demo song | Render, ms | Median callback | 99th percentile | Longest |
|---|---:|---:|---:|---:|
| `night-drive` | 1,004 | 15.5 | 20.8 | 30.8 |
| `black-ice` | 7,549 | 76.1 | 89.7 | 104.4 |

What made the engine faster:

- Remember the result of the pan law beside the pan. A sine and a cosine for each strip and voice were worked out again at each step of a volume curve.
- When one gain moves, set the target of that gain, not of every strip.
- Keep the end of the used part of a pool. Every loop over the voices went through all 128 slots, mostly empty ones.
- Write a log into the snapshot of the state only when it has changed.
- Ask once for a callback whether a mixer strip is silent. A silent strip without effects, delay or print costs nothing but the step of its faders.
- Run the left and the right side of a fader in one vector, and add up the squares for the meter in frame order, so the readings keep their bits.
- Work out the gains of a clip or a gliding voice for 32 frames first, then read the sample.

An edit takes 39 µs on its way to the engine in a project with 5,000 notes: a new channel volume with its undo step, the processors, the new song, the queue, and a callback that takes the song.

| Work | Time |
|---|---:|
| Open a project with 5,000 notes in 50 patterns | 0.66 ms |
| Compile it, as after every edit | 31 µs |
| Compile 4,000 audio clips, half of them stretched | 199 µs |
| Compile eight envelopes of 1,000 points with 100 clips each | 17 µs |
| Read the 543 factory presets | 6.7 ms |
| Import an FL Studio project with 400,000 notes | 18 ms |
| Decode 33 s of stereo from FLAC, Vorbis, AAC, MP3 | 9.3, 11.8, 8.3, 13.2 ms |
