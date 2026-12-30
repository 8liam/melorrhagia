# Processors and plugins

Instruments and mixer effects are processors. The package `plugin` in `daw/plugin` says what one is, without files, window or engine, so the built-ins and the hosts for CLAP, VST3 and Audio Units follow the same rules. This page describes those rules, each built-in, and the hosts. [writing-blood.md](writing-blood.md#add-a-processor) shows how to add a built-in.

## Pieces

| Piece | Where | Thread | Role |
| --- | --- | --- | --- |
| `Processor` | `daw/plugin/processor.blood` | audio, after `prepare` | Renders blocks and applies events |
| `ParamDescriptor` | `daw/plugin/param.blood` | any | Id, name, range, default and texts of a parameter |
| `AnyProcessor` and the catalog | `daw/plugin/builtins` | interface | All built-ins, by id |
| `Processor` and `Controller` of a hosted plugin | `daw/hosting` | audio, interface | The same for a third-party plugin, with its state and window |
| `ProcessorHost` | `daw/project/processors` | interface | Keeps one instance for each instrument channel and effect slot in step with the project |

These are the parts of the trait. [processor.blood](../daw/plugin/processor.blood) has the comments and the rest:

```blood
pub trait Processor {
    fn prepare(mut p: Self, setup: ProcessSetup)          // interface thread, allocate here
    fn reset(mut p: Self)
    fn process(mut p: Self, block: Block, mut left: [f32], mut right: [f32])
    fn set_param(mut p: Self, id: ParamId, value: f64)
    fn latency(_p: Self) -> u32 { 0 }
    fn sidechain_input(_p: Self) -> bool { false }
    fn accepts_notes(_p: Self) -> bool { false }
    fn report(_p: Self, mut _live: Live) {}               // what the editor shows
}
```

`Block` carries `frames`, the planar stereo `input`, the `events` of the block sorted by offset, and `transport` (playing, tempo, position in beats, beats per bar). The outputs are the slices beside it. Instruments overwrite them and get silent inputs. Effects read the inputs and write the outputs.

`position_beats` is exact, not rounded to a tick (a tick is 1/96 of a beat). An effect gets the position of the audio it is given: when latent effects run before it, or its bus waits for a slower one, its position is earlier by the same number of frames. Weave does the same for each node. So a synced effect stays on the beat behind a latent one, and its position can be below zero just after the song starts or loops. Notes from `note_target` and automation are not held back this way, so behind a latent effect they still act early by its latency.

An effect whose `sidechain_input` returns true gets `block.sidechain`: planar stereo key audio while it sits on a mixer track. Every sidechain send into that track sums into one key, silent when none play. Other processors get `.None`. The compressor and gate use it through their `Sidechain` choice parameter (id 7): Internal detects on their own input, External on the key. External with no key detects silence, so the gain stays at rest (open on the compressor, closed on the gate). The ducker reads it when its `Trigger` choice (id 0) is Sidechain: each hit on the key starts one duck cycle. The vocoder plays the key as its carrier when `Carrier source` (id 12) is Sidechain.

Events are note on and note off (key, velocity, MIDI channel, optional note id), all notes off, pitch bend (from -1 to 1, centre 0), note expression and parameter changes, each at a frame offset inside the block. A note expression changes one sounding note, found by key, channel and note id: bend in semitones, pressure 0 to 1 or timbre 0 to 1 with 0.5 neutral. A note starts neutral. Wavetable, Synth, FM and Filament follow it per voice: bend moves the pitch, pressure adds up to 60% gain and timbre moves the filter up to two octaves either way. Prism, Xenology and Atlas follow the bend only. The other built-in instruments ignore it. `kit.Segmented` splits a block at the offsets of its events, so the built-ins get sample-accurate changes without writing that loop each time.

## Parameters and state

A `ParamDescriptor` has a numeric id, a name, `min`, `max`, `default` and a kind: continuous with a unit and a curve, stepped, a choice with labels, or a toggle. Values are plain `f64` in the parameter's own units, as in CLAP. The descriptor maps them to a knob position from 0 to 1, logarithmic curves included, and writes the display text.

What an editor shows live goes through `report`. The host lends the processor a `plugin.Live` that it allocated and cleared, and only while an editor is open. The processor copies out its levels, gain reduction or spectra, and the interface thread draws them. An effect made with `kit.EffectProcessor.metered` reports input and output peaks, gain reduction, and the output's correlation and width by itself.

A project stores each processor as its id plus the parameter values that were set, sorted by id, and an opaque blob in base64. Unset values use the default. On load the blob is restored first, then the values. Before a save, the host asks each hosted plugin for its blob.

A parameter's id is its position in the processor's list, so new parameters are only ever appended, and their defaults keep the old sound. An existing range never changes: automation clips store positions from 0 to 1 on the parameter's range, so a wider range would move every saved envelope. The reverb's 100 s tails show the way around it: `Decay` keeps its 0.1 to 20 s range and a second parameter, `Decay scale` (1 to 5), multiplies it. The [frozen answers](parity.md) hold renders of old settings bit for bit.

A processor whose id is not known keeps its settings untouched through load and save. Its instrument channel is silent, its effect slot is skipped, the mixer shows the id with "(not installed)", and the editor says that the settings are kept. When a later scan finds the plugin, the instance is made with the saved state.

## Presets

A preset is a processor id, its state and a name, saved as a small JSON file with the extension `.ospreset` and a `version` field. Files with a newer version are refused. Loading one into an instrument or effect is one undo step. The preset must be for the same processor id.

| Where | Path |
|-------|------|
| Factory | `assets/presets/<group>/<processor>/<name>.ospreset`, in the package beside `packs` |
| User | `<config dir>/presets/<processor id>/<name>.ospreset`, with `:` and other odd characters in the id replaced by `_` |

The factory presets are tables in `daw/plugin/preset/factory/packs`. [writing-blood.md](writing-blood.md#factory-presets) says how to add one and write the files.

The Sampler's blob is a UTF-8 path. A file inside the packs folder is stored as `pack:/<relative path>`, so presets and projects survive moving the install. A processor never opens a file: whoever creates it hands the decoded audio over.

## Real-time rules

- `prepare` runs on the interface thread. Allocate buffers there.
- `process`, `reset`, `set_param` and `report` must not allocate, lock or block. `testkit.Rig` counts allocations in every test that renders sound.
- A processor that cannot promise this returns `false` from `realtime_safe`. Hosted plugins do.
- Instances travel to the audio thread in a box and come back through the garbage queue, so they are freed on the interface thread.

[writing-blood.md](writing-blood.md#the-audio-thread) lists the hidden allocations.

## How the host drives a processor

1. An edit changes the project, and undo with it.
2. `ProcessorHost.sync` compares the project with the instances. New, replaced or reloaded processors are made, prepared and sent. Removed ones are taken out. A change in parameter values only sends the values.
3. The song is compiled, which gives each instrument channel and enabled effect its slot in the engine, and swapped in.
4. The renderer queues notes from patterns, the playlist and the typing keyboard as events with their offsets. It runs instruments into the voices of their channel, then each track's effects before its fader. Mix is `dry * (1 - mix) + wet * mix`.
5. Knob drags send values through the command queue without an allocation, and commit one edit on release.

An export makes fresh instances, so a render never shares state with live playback.

## Built-ins

The catalog in `daw/plugin/builtins` has 71 processors: 23 instruments and 48 effects. The id is what a project saves and what `add_instrument_channel` and `add_effect` take. `get_processor_params` lists every parameter with its id, range, unit and choices; parameters are set by name or id with `set_processor_param`. Parameter counts grow as processors gain features, so treat `get_processor_params` as the source of truth.

| Id | Name | Kind | Parameters |
| --- | --- | --- | --- |
| `openstudio.synth` | Synth | instrument | 8 |
| `openstudio.triosc` | Tri Osc | instrument | 41 |
| `openstudio.stack` | Stack | instrument | 155 |
| `openstudio.kick` | Bass Drum | instrument | 6 |
| `openstudio.drums` | Drum Synth | instrument | 4 |
| `openstudio.sampler` | Sampler | instrument | 15 |
| `openstudio.slicer` | Loop Slicer | instrument | 710 |
| `openstudio.pads` | Drum Pads | instrument | 146 |
| `openstudio.fm` | FM Synth | instrument | 13 |
| `openstudio.atlas` | Atlas | instrument | 70 |
| `openstudio.prism` | Prism | instrument | 370 |
| `openstudio.hexfm` | Hex FM | instrument | 113 |
| `openstudio.strand` | Strand | instrument | 15 |
| `openstudio.grain` | Grain Cloud | instrument | 18 |
| `openstudio.stepbass` | Step Bass | instrument | 78 |
| `openstudio.thump` | Thump | instrument | 17 |
| `openstudio.xenology` | Xenology | instrument | 239 |
| `openstudio.tines` | Tines | instrument | 19 |
| `openstudio.wavetable` | Wavetable | instrument | 102 |
| `openstudio.drawbar` | Drawbar | instrument | 31 |
| `openstudio.bellwood` | Bellwood | instrument | 19 |
| `openstudio.filament` | Filament | instrument | 82 |
| `openstudio.delay` | Delay | effect | 15 |
| `openstudio.eq` | Equalizer | effect | 43 |
| `openstudio.compressor` | Compressor | effect | 8 |
| `openstudio.limiter` | Limiter | effect | 4 |
| `openstudio.gate` | Gate | effect | 8 |
| `openstudio.filter` | Filter | effect | 39 |
| `openstudio.distortion` | Distortion | effect | 8 |
| `openstudio.floorline` | Floorline | effect | 12 |
| `openstudio.chorus` | Chorus | effect | 5 |
| `openstudio.flanger` | Flanger | effect | 6 |
| `openstudio.phaser` | Phaser | effect | 7 |
| `openstudio.reverb` | Reverb | effect | 18 |
| `openstudio.convolver` | Convolver | effect | 4 |
| `openstudio.plate` | Plate | effect | 6 |
| `openstudio.spring` | Spring | effect | 6 |
| `openstudio.shimmer` | Shimmer | effect | 8 |
| `openstudio.waveshaper` | Waveshaper | effect | 15 |
| `openstudio.crusher` | Crusher | effect | 7 |
| `openstudio.undertow` | Undertow | effect | 15 |
| `openstudio.grainhaze` | Grain Haze | effect | 13 |
| `openstudio.dustdeck` | Dust Deck | effect | 17 |
| `openstudio.tape` | Tape | effect | 10 |
| `openstudio.rotary` | Rotary | effect | 16 |
| `openstudio.tremolo` | Tremolo | effect | 8 |
| `openstudio.ducker` | Ducker | effect | 17 |
| `openstudio.vocoder` | Vocoder | effect | 17 |
| `openstudio.pitch_shifter` | Pitch Shifter | effect | 6 |
| `openstudio.pitch_corrector` | Pitch Corrector | effect | 21 |
| `openstudio.formant` | Formant Shifter | effect | 6 |
| `openstudio.descant` | Descant | effect | 48 |
| `openstudio.deesser` | De-esser | effect | 6 |
| `openstudio.doubler` | Doubler | effect | 6 |
| `openstudio.rider` | Vocal Rider | effect | 5 |
| `openstudio.tuner` | Tuner | effect | 1 |
| `openstudio.stereo` | Stereo | effect | 15 |
| `openstudio.shift` | Shift | effect | 129 |
| `openstudio.stutter` | Reelcut | effect | 9 |
| `openstudio.slackline` | Slackline | effect | 14 |
| `openstudio.multiband` | Multiband Dynamics | effect | 68 |
| `openstudio.tideline` | Tideline | effect | 114 |
| `openstudio.trisquash` | Tri-Squash | effect | 22 |
| `openstudio.maximizer` | Loudness Maximizer | effect | 3 |
| `openstudio.soft_clipper` | Soft Clipper | effect | 5 |
| `openstudio.grit` | Grit | effect | 8 |
| `openstudio.transient` | Transient Shaper | effect | 7 |
| `openstudio.visualizer` | Visualizer | effect | 3 |
| `openstudio.spectrum` | Spectrum Analyzer | effect | 4 |
| `openstudio.weave` | Weave | effect | 10 |
| `openstudio.weave_synth` | Weave Synth | instrument | 9 |

## Bellwood

`openstudio.bellwood` is modal mallet percussion with 24 voices. Each key strikes a body that rings as eight modes, each a decaying phasor: a complex state rotated and shrunk every frame, so a pitch bend moves the ring without changing its level. Model picks the body. Wood Bar and Metal Bar are tuned bars with their second and third modes near the fourth and tenth harmonics; Wood Bar damps its upper modes fast and Metal Bar rings four times as long. Free Bar is an untuned free-free beam (1, 2.76, 5.40, 8.93 and up), Bell is pitched at its nominal with the prime an octave and the hum two octaves down, Tine is a clamped-free beam (1, 6.27, 17.55) with a little second and third harmonic, and Glass is a thin bowl.

The mallet is a half-sine contact pulse with an area of 1. Hardness sets the contact time from 6 ms (yarn) to 0.25 ms (plastic), and a shorter pulse reaches higher modes, so the brightness comes from the strike itself rather than a filter. Velocity Hardness lets a harder strike harden the mallet; Velocity sets how much velocity changes the level. Position moves the strike from the centre, which leaves out modes with a node there, towards the end. Mallet Noise adds a contact burst. Decay is the fundamental's ring time at middle C, halving every 24 keys up; Damping shortens the upper modes in proportion to their ratio, and Stretch spreads them out or squeezes them in.

Resonator adds a tube under the bar: a second phasor 1.5 cents sharp of the fundamental that fills over 25 ms and rings 1.5 times as long, so it swells and beats slowly against the bar. Striking a key that still rings adds to the ring instead of restarting it, as a real bar does. Release damps a body after its note off. Sustain is a toggle that holds every body past its note off until it is turned off, at which point those whose keys are up are damped; link it to CC 64 with `link_controller` for a sustain pedal, since the engine sends no pedal events. Motor is a vibraphone-style amplitude wobble at Motor Rate, and Spread pans keys across the field (and offsets the motor between the sides). Tone is a low-pass after the voice sum, then Tune, Fine and Level. Fine pitch on notes is not played: `NoteEvent` does not carry it. The editor shows the struck modes as stems on an octave axis and the summed ring over 8 seconds, both from the functions the voice uses. Its factory presets are under `Instruments/Bellwood/`.

## Filament

`openstudio.filament` is an additive synth and resynthesizer: 82 parameters, 16 voices, up to 512 partials each and 8 unison copies. A voice plays a partial map, a list of moments that hold the pitch, level and noise of a sound. Nine maps are generated (Saw, Square, Reed, Choir, Voice, Bell, Glass, Growl, Wind) and the tenth Source, File, is made from an audio file or a picture.

The voice sums its partials with an inverse FFT. Each partial is deposited as the eight bins of a Blackman-Harris lobe, the frame is transformed back, reshaped to a triangle and overlapped four times. Frames are 20 ms, rounded up to a power of two, and start on the note, so a note begins on its exact sample and there is no latency. Pitch, level and modulation change once per hop, about 5 ms, so attacks are softer than an oscillator's. The tests compare it with a plain bank of sines: the two agree to -80 dB.

`analysis.blood` turns up to 30 seconds of a file into a map. It finds spectral peaks in 60 ms windows, corrects their frequencies by reassignment and joins them into tracks. Short or shaky tracks go to the noise layer with whatever the partials leave behind. A pitch detector checked against the harmonics gives the melody and the root. A steady tone comes back within 0.01 cents in the tests, whatever the file's sample rate. Consonants, drums and dense mixes come back softened, since everything that is not a steady partial is played as shaped noise. A PNG up to 4096 pixels a side is read left to right over four seconds, with its rows as harmonics (the bottom row is the first) and brightness as level.

The blob is the file's path, as the Sampler's is. The app decodes and analyzes the file on a worker and shows the progress in the editor. The old instance plays until then, also after an undo, a preset or opening a project. Offline renders analyze when the processor is created. A map is kept while anything plays it, and so are the last eight. A file that cannot be read plays the Saw map and keeps its path. Of a longer file it reads the first 30 seconds.

Scan Position, Scan Speed (negative plays backwards), Freeze and Scan Mode move through the map without changing pitch. With Auto Root a file plays at the pitch of its key; Pitch Follow sets how much of its melody remains. Formant Keep holds the spectral envelope still while the pitch moves, and Formant Shift moves it. Noise Balance fades from partials only to noise only.

Shape draws a gain curve over the harmonics with six points. Ripple is a phaser or comb over the partials, Blur smears levels over time, and Harmonic Stretch widens or narrows the octaves between harmonics. A low-pass follows with a slope of up to 96 dB per octave. The amp envelope, Env 2, two LFOs, velocity, key and a random value per note feed a six-row matrix. Pitch bend is kept per channel with channel 0 as the master, and note bend, pressure and timbre move each voice's pitch, gain and cutoff. Past -3 dB the output bends towards full scale.

The editor has Source, Spectrum and Motion tabs. The map is drawn as a ridge with the scan position lit. Load a file with the button above the tabs, or drop one from the browser on that row or on the channel. The ten presets are under `Instruments/Filament/`.

## Multiband Dynamics

`openstudio.multiband` splits the signal into 3 to 5 bands (Bands) with 4th-order Linkwitz-Riley crossovers. Every band also runs through an allpass at each split above it, so the bands stay in phase and sum back flat: within 0.1 dB from 40 Hz to 17 kHz in the tests, at every band count.

Each band has a stereo-linked peak follower with Attack and Release. Over Threshold it cuts by Ratio, or by everything with Limit on. Under Up Threshold, Upward (0 to 100%) sets how far the level is lifted toward it, by at most 36 dB, and the lift fades out between -70 and -80 dBFS. An Up Threshold above Threshold acts as if equal. Knee (0 to 24 dB) softens both. Gain is the band's makeup. Bypass passes a band untouched; Solo mutes the bands that are not soloed, and a solo on a band that is not in use does nothing.

Input drives the bands. Depth scales the gain changes of all bands in dB and leaves their Gain alone. Mix blends against the sum of the unprocessed bands, after Input and the lookahead, so a parallel blend does not comb filter. Output comes next, and a brickwall limiter with 1.5 ms of lookahead holds Ceiling last, so no Output setting can pass it. Lookahead (0 to 10 ms) delays the bands behind their detectors; both lookaheads are reported as latency. Sidechain on External feeds the detectors from the sidechain sends into the mixer track, split at the same crossovers, so a kick ducks only the bands it sounds in.

The parameters after id 8 and the band block at id 200 were added later. With them at their defaults an old project renders bit for bit as before. The editor draws the band gains over the live output spectrum with a handle at each crossover in use, and a gain meter per band.

Eight presets live under `Effects/Multiband Dynamics/`. Over the Top is the OTT-style squash (hard cuts, 75% Upward, Depth at 60%), Gentle Master works at 1.8:1 and below with wide knees, Vocal De-Harsh only touches 2.2 kHz and up, and 808 Tame holds the sub and evens out the harmonics.

## Tri-Squash

`openstudio.trisquash` splits the signal into three Linkwitz-Riley bands (Low Crossover 60 to 500 Hz, default 88 Hz; High Crossover 1 to 8 kHz, default 2.5 kHz). Each band has a stereo-linked RMS detector with a 10 ms window. Above the band's Down Threshold it cuts by the Down Ratio. Below its Up Threshold it lifts by the Up Ratio, by at most 36 dB, and the lift fades out between -70 and -80 dBFS so silence and hiss stay down. Attack and release are fixed per band (47.8/282 ms low, 22.4/282 ms mid, 13.5/132 ms high) and Time scales them from 0.2x at 0% to 5x at 100%.

Depth multiplies every band's gain change in dB, the band gains included, so Depth 0 leaves the bands untouched. Mix blends against the sum of the unprocessed bands rather than the raw input, so a parallel blend does not comb filter at the crossovers. That sum is an allpass: at Depth 0 the output has a flat magnitude but is not a sample-exact copy of the input.

## Grain Haze

`openstudio.grainhaze` granulates live input. Each channel is written into a circular buffer that holds up to 4 s; Buffer (250 ms to 4 s) sets how much of it the grains reach. A scheduler starts grains at Density per second with 30% timing jitter, at most 64 at once, each Grain Size long and shaped by the Grain Cloud windows (Hann, Triangle, Trapezoid, Gaussian). A grain starts up to Position Spread behind the write head, plus whatever a pitched-up grain needs so it never overtakes the head, and a grain too long to fit the buffer at its rate is shortened.

Each grain plays at Pitch plus a random offset of up to Random Pitch semitones either way. Scale Lock (Off, Major, Minor, Pentatonic, Chromatic) snaps that sum to the nearest scale step, counted from the input's own pitch: there is no pitch detection, so the scale's root is whatever note comes in. Reverse is the chance a grain plays backwards, and Stereo Spread pans each grain at random.

Freeze stops all writes, so the grains keep reading the last Buffer of audio after the input stops, wrapping inside it. Feedback writes the wet signal back into the buffer through a 5 kHz one-pole low-pass and a tanh, so it stays bounded at its 95% maximum. Mix 0 returns the input unchanged. The random source has a fixed seed and restarts on `prepare` and `reset`, so renders repeat exactly. The buffers are allocated in `prepare`, where the sample rate is known, never in `process`.

## Dust Deck

`openstudio.dustdeck` ages a loop or melody like a worn tape played back off a dusty record. Undertow covers lo-fi filtering and under-water sounds; Dust Deck is about the playback medium.

The tape half reads the signal from a delay line around a fixed 12 ms, swung by Wow (up to 25 cents, 0.1 to 4 Hz, plus slow random drift) and Flutter (up to 8 cents, 2 to 20 Hz). Stereo wobble runs the right channel's wow and flutter up to a quarter cycle behind the left, so the image drifts like a misaligned head. Tape speed (1.875, 3.75, 7.5 or 15 ips) sets the high roll-off corner (6.5, 10, 15 kHz or open), the Head bump centre (50, 65, 80 or 100 Hz) and how hard Saturation drives the tape: slower tape saturates sooner. Hiss is soft noise added before the roll-off.

The vinyl half adds Crackle (clicks at Crackle density per second, panned at random), Dust (up to 400 fine ticks a second), Pops (rare low thumps, in both channels) and Rumble (noise under 32 Hz that swells at 33 1/3 rpm). Wear is the macro: it adds wow, flutter, saturation, hiss, crackle, dust, pops, rumble and up to 2 dB of head bump, and pulls the roll-off down towards 4 kHz.

Every noise layer comes from one seeded generator that draws the same values every frame, so renders repeat sample for sample. The dry signal is read from the same line at the base delay and the effect reports 12 ms of latency. With every amount at zero and the tape at 15 ips it gives back the input unchanged, and Mix at 0 is the dry signal exactly. Six presets live under `Effects/Dust Deck/`: Light Tape, Worn Cassette, Dusty Vinyl, Broken VHS, Lofi Melody and Plugg Dust.

## Descant

`openstudio.descant` is a vocal harmonizer for a monophonic lead. The YIN detector of the pitch corrector and tuner follows the lead, and up to four voices sing with it. In Intervals mode each voice sits a scale degree away (Mode Scale, counted in the Key and Scale, so a third is three or four semitones as the key asks) or a fixed number of Semitones. In MIDI notes mode the voices sing the notes held on the instrument channels whose `note_target` is its mixer track. A voice keeps its note while it is held; with more notes than voices the newest win. Mute the channel to hear only the harmony.

Correction pulls the lead towards its nearest scale note, and the interval voices move with it, so the chord stays in tune with itself. In MIDI notes mode the voices are always on their notes and Correction takes out the vibrato they copy from the lead. Glide is the time constant of pitch moves. Consonants and breaths keep the last shift.

Each voice has Level, Pan, Detune (cents), Delay (0 to 100 ms), Keep Formants and Formant (semitones). Voices read the mono sum through the pitch shifter's taps. The taps fit their window to the detected period so the two crossfade in phase and a held note keeps a steady level. A second stage then restores or moves the spectral envelope, two voices to one stereo stage. Stages with nothing in them do not run.

The latency is 20 ms plus one formant frame (2,048 frames at 48 kHz), about 63 ms, whatever the settings. The lead is delayed to match, and with Correction at 0 it is otherwise untouched.

The editor draws five lanes, the lead and each voice, with a line through them at the lead's pitch.

## Tideline

`openstudio.tideline` is an eight-band dynamic EQ. Each band has a Shape (Bell, Low shelf, High shelf, Low cut, High cut, Notch), Frequency, Gain, Q, a Slope for cuts (12 to 48 dB/oct) and a Channel (Stereo, Mid or Side). At its defaults the plugin returns the input bit for bit.

Dynamics turns a bell or shelf into a moving band; cuts and notches have no gain and stay still. When above acts while the band's level is over Threshold, When below while it is under. The gain moves by `1 - 1/Ratio` dB for each dB past the threshold, with a 4 dB soft knee, and stops at Range. A negative Range cuts and a positive one boosts, so the two modes give downward and upward compression and expansion. Attack and Release are time constants of the gain in dB.

The detector hears only the band's own part of the spectrum: a band-pass for a bell, the shelf side for a shelf, and mid or side alone when Channel says so. It listens to the plugin's input, so bands do not affect each other's detection. It combines the filtered key with a copy turned by 90 degrees, which reads a tone at the band's frequency without ripple. Fast times therefore do not distort low notes.

Key picks what the detector hears, per band: Internal, or External for the sidechain sends into the mixer track. A track has one key signal, so all External bands share it, each filtered to its own range. External with no send leaves the band at rest in both modes.

The filters are designed to match their analog prototypes (`design.blood`), so treble bells keep their width: a +12 dB bell at 14 kHz is within 1 dB of the analog curve at 20 kHz, where a bilinear one is 5.7 dB low at 48 kHz. A cut is the exact inverse of the same boost. They run as state-variable filters, which stay stable while the gain moves every four frames.

Phase set to Linear convolves with a symmetric kernel drawn from the same curves: 8192 taps up to 50 kHz, 16384 above. It adds 4608 frames of latency at 44.1 and 48 kHz (8704 above 50 kHz), which the host compensates. The kernel follows the dynamics every 512 frames with a cross-fade, delayed to stay in line with the audio, so attacks under about 10 ms are softer than in Zero latency. Switching Phase live clears the path and leaves a short gap.

The editor draws the input spectrum as a filled area and the output spectrum as a line. The accent curve is the live response with the dynamics in it, and a faint curve shows it at rest. A second curve appears for the side signal once a band works on mid or side. Drag a numbered node for frequency and gain (Q for shapes without a gain), scroll for Q, double-click to reset the gain and right-click to switch the band. A dynamic band shows how far it may move and where it is. The chips below show each band's live gain change, and the selected band's controls sit under them. A drag is one undo step.

## Tape

`openstudio.tape` is a saturator first. Dust Deck ages the playback medium; Tape is for driving a bus or melody into warm compression. Drive (0 to 24 dB) pushes the signal into a tanh that Bias (-1 to 1) offsets, so one half of the wave saturates sooner and the curve adds even harmonics. The offset is taken back out and the result divided by the curve's slope at rest, so silence stays silent and quiet input gains exactly the Drive. Loud input flattens towards full scale. A DC blocker follows.

Wow (up to 2.5 ms at 0.55 Hz) and Flutter (up to 0.25 ms at 6.5 Hz, with a quieter 2.7 Hz component) swing the read point of a delay line around a fixed 4 ms. The dry path reads the same line at 4 ms, so Mix stays phase-aligned, and the effect reports those 4 ms (192 frames at 48 kHz) as latency. Hiss (up to -42 dBFS, tilted up, different per channel) is added after the saturation and before Head bump (a 0 to 9 dB low shelf at Bump freq, 40 to 160 Hz, with a Q of 1.1 so it humps before it shelves) and Roll-off (a 2 to 20 kHz Butterworth low-pass). The editor draws the transfer curve at the current Drive and Bias. Three presets live under `Effects/Tape/`: Warm Bus, Cassette Wobble and Hot Reel.

## Ducker

`openstudio.ducker` shapes volume in time with the song, the classic sidechain pump without a kick. Shape picks the curve drawn over one cycle: Pump (drops at once and recovers by 80% of the cycle), Smooth (a cosine), Gate (down for the first 40%), Ramp (a straight rise) or Custom (straight lines through four time and level points that wrap from the last back to the first). Tension bends Pump, Smooth and Ramp and lengthens or shortens Gate. Rate sets the cycle from 2/1 to 1/16, with triplet and dotted lengths; Depth scales the drop; Offset moves the cycle against the beat.

With Trigger on Tempo, the cycle is locked to the song: at each block start where the song position moved (or playback started) the beat counter jumps to `position_beats`, and it runs on at the tempo between blocks and while stopped (120 BPM when the host gives none). A seek or loop wrap lands on the right phase straight away. With Trigger on Sidechain, the key from the track's sidechain sends is followed with an instant attack and a 20 ms release. Crossing Threshold starts one cycle; when it ends the volume holds at full until the next hit, and the key must fall 6 dB under Threshold before it can trigger again. No key, no ducking. Attack and Release (0 ms is instant) smooth the volume as it falls and rises, so Gate does not click.

The editor draws the duck curve with a playhead at that position. Four presets live under `Effects/Ducker/`: Pump 1-4, Pump 1-8, Swell 1-2 and Kick Sidechain.

## Vocoder

`openstudio.vocoder` is a channel vocoder. The track's input is the modulator, usually a voice. Carrier source picks what it shapes: Internal plays the built-in carrier, so it talks with no routing; Sidechain plays the key from the track's sidechain sends, so a synth sent with "Sidechain to this track" spells out the words. Sidechain with no send is silence; MIDI plays the internal carrier at the notes routed to the track. The internal carrier is a polyBLEP saw, a pulse, noise, saw with 30% noise or a supersaw (five saws spread by Detune, up to 40 cents each way), at Pitch (MIDI 24 to 84) as a Unison, Fifth, Minor, Major or Stack chord.

In MIDI mode (Carrier source id 12, value 2) the vocoder accepts notes: give an instrument channel a note target of the vocoder's mixer track and its notes, from patterns or a live keyboard, play up to eight carrier voices. Each held key plays the Chord on top of its own pitch, so Unison is one voice per key and Stack four. Pitch is ignored. Voices start in 3 ms and fade over Note release (id 15, 5 to 2000 ms) after the note off. Glide (id 14, 0 to 1000 ms) slides each new note from the last one; a note's own Porta or Slide flag wins. Pitch bend moves every voice up to 2 semitones, and a note's fine pitch detunes its voices. Velocity is ignored, so a chord's level does not depend on how hard it was played; held voices add by power. A new note takes the voice already holding that key, a free one, the quietest released one, or else the oldest. Noise and the noise share of Saw and noise open only while a voice sounds, so MIDI mode with no notes is silence. Detune is id 16. Glide, Note release and Detune were appended, so older projects load unchanged.

Bands (8, 16, 24 or 32) splits both signals with log-spaced pairs of state-variable band-passes from Low band to High band (capped at 45% of the sample rate). Band width scales every Q. Each modulator band has a peak follower with Attack and Release, and its level scales the matching carrier band. Formant shift (-12 to 12 semitones) moves the carrier bands against the modulator ones, so the voice sounds smaller or larger. Changing the band count while playing retunes in place; bands that start playing again begin from silence. Sibilance mixes a 24 dB per octave high-pass of the input at 5 kHz back in, so "s" and "t" stay clear over a pitched carrier. Output and Mix finish it. The result is the same on both channels. Nothing allocates on the audio thread, and a NaN or infinite key or input frame is treated as silence before it reaches the filters.

The editor draws the carrier's filter bank over the level of each modulator band, next to the input and output meters. Nine presets live under `Effects/Vocoder/`: Classic Robot, Glass Stack, Low Formant Fifths, Pocket Radio and Whisper Bank use the internal carrier; Talking Synth and Sidechain Choir read the sidechain; MIDI Choir (supersaw, long note release) and MIDI Glide Lead play routed notes.

## Reelcut

`openstudio.stutter` (Reelcut) is a tempo-synced time and volume sequencer for stutters, tape stops, half-time and gates. It overlaps Shift, so it reuses Shift's breakpoint `Shape`, and differs in three ways: the curves live in the blob rather than in parameters, there are sixteen switchable patterns, and the editor curves are drawn on. Each pattern holds two curves of 2 to 64 `[x, y]` points over one cycle, with `x` never falling (equal `x` makes a vertical step). The volume curve is the gain. The time curve is where in the cycle playback reads: the rising diagonal plays straight through, a flatter line slows down, a falling line plays backwards and a step down repeats. A point ahead of the input plays live.

Length sets the cycle (1/2, 1, 2 or 4 bars). The read delay is `(x - y)` times the cycle, capped at one bar, and the history buffer holds 8 seconds (one 4/4 bar at 30 BPM). It is allocated in `prepare` at the session rate, so tempo changes never allocate; slower bars read at most 8 seconds back. Trigger on Bar follows `position_beats` at each block where the song moved, so cycles start on bars; Free restarts the cycle when playback starts and then runs on its own. Pattern is a choice parameter, so automation switches patterns. MIDI notes switch them too, like FL's Gross Beat: Reelcut reads notes, so a channel's `note_target` on its track sends them in on their own frames. Base note (MIDI key 0 to 112, default 60) plays pattern 1 and each key above it the next one; keys outside those sixteen are ignored. The newest held key plays, a release falls back to the next newest, and with none held the Pattern parameter's slot plays, so a slot with no notes routed behaves as before. Hold set to Restart starts the cycle on the note's frame, where Follow keeps it on the song or free clock. Latch keeps the last pattern after its release until all notes off (stop or panic). Velocity mix scales Mix by the note's velocity. Every change of the playing pattern, by note or parameter, crossfades from the note's frame over Smooth or at least 2 ms, with the old head keeping its gain and mix, so a switch never clicks even with Smooth at 0. Smooth (0 to 20 ms) sets both the crossfade when the read position jumps more than 8 frames and a linear volume slew, so a full-range gate step takes that long. Non-finite input samples are written as zero, and bad tempo, meter and position values fall back to 120 BPM in 4/4.

An empty blob loads the factory bank, so a project saved before an edit, or a new instance, sounds the same. The bank saves as JSON with a version field. Missing patterns come from the factory bank, and points are clamped, sorted and capped on load. Slots 1 to 8 are Half-time, Triplet stutter, Tape stop, Reverse tail, Gate 1-16, Quarter repeat, Build roll and Beat pump; slots 9 to 16 play straight, and new instances start on slot 9. Eight presets under `Effects/Reelcut/` pick those slots. The editor shows the selected pattern's two curves with a playhead. A click adds or moves a point and an Alt-click removes one; each click is one undo step. `set_stutter_pattern` draws a pattern over MCP.

## Slackline

`openstudio.slackline` (Slackline) runs a time and a volume envelope over one tempo-synced cycle: half-time, tape stops, stutters, scratches, gates and pumps. Each envelope has its own bank of 36 slots, picked by the Time slot and Volume slot parameters, by automation or by MIDI notes.

Reelcut is not extended to do this because its saved shape does not fit. Automation stores its Pattern choice as a share of the range, so 36 patterns instead of 16 would move every switch in a saved envelope. Its volume and time curves also share one pattern number, keys past its sixteenth are ignored today, and its time curve is capped at one bar.

A curve is 2 to 64 `[x, y, tension]` points, with `x` never falling (equal `x` makes a step). The tension, -1 to 1, bends the segment that ends at its point into `t^(2^(3 * tension))`: positive starts slow, negative starts fast. The volume curve is the gain. The time curve is how live playback is: 1 is live and 0 is one cycle ago. A flat line plays at normal speed, a line falling by half over a cycle plays at half speed, one falling by a whole cycle stands still, a steeper one reverses, a rising one speeds up, and a step down repeats. On the grid, a staircase is a stutter.

Length sets the cycle (1/2, 1, 2 or 4 bars). The record buffer holds 24 seconds, which is four 4/4 bars at 40 BPM; slower songs read at most 24 seconds back. It is allocated in `prepare`, and a reset only forgets how much was recorded, so clearing it costs nothing on the audio thread. Read positions are `f64` and fractional reads use a cubic through four frames, so a 1 kHz tone at half speed over four bars keeps every other sound below -60 dB. With the time curve at 1 and the volume at 1 the output is bit-identical to the input, and latency is always 0.

A jump of the read position leaves the old read head fading out under the new one over Crossfade (0 to 50 ms). Up to eight heads fade at once and their shares always add up to one, so a switch in the middle of a fade does not click either. Attack and Release set how long the volume takes to rise and fall over its full range. A change of slot, curve, Length or Volume mix takes at least 3 ms even with all three at 0. Time mix blends the shifted signal with the live one, and Volume mix sets how deep the volume envelope cuts.

Slackline reads notes, so a channel's `note_target` on its track switches slots on the notes' own frames. Time key (default 48) plays time slot 1 and each key above it the next slot; Volume key (default 12) does the same for the volume slots, so the two default ranges sit side by side. Each envelope follows its own newest held key, and with none held its slot parameter. Hold set to Restart starts that envelope's cycle on the note. Latch keeps the last key after its release until all notes off. Velocity mix scales Time mix or Volume mix by the key's velocity. Trigger works as in Reelcut.

The blob is JSON and holds only the slots that differ from the factory bank, so an empty blob is the factory bank and its curves can never change. An edited curve travels to the running processor as a value, so drawing during playback keeps the record buffer. The editor shows the picked slot with a playhead and all 36 slots as thumbnails, with a ring on the one playing. A click adds a point, a drag moves it on the grid, dragging the square in the middle of a segment bends it, and an Alt-click removes a point or a bend. Each drag is one undo step. `set_stutter_pattern` draws a slot over MCP. Eight presets live under `Effects/Slackline/`.

The factory slots. Slots 31 to 36 are straight and full, to draw on:

| Slot | Time | Volume |
| --- | --- | --- |
| 1 | Straight | Full |
| 2 | Half-time | Pump |
| 3 | Half-time, twice | 808 pump |
| 4 | Two-thirds speed | Pump on 1 and 3 |
| 5 | Quarter speed | Pump 3-3-2 |
| 6 | Tape stop | Gate sixteenths |
| 7 | Tape stop, second half | Trance gate |
| 8 | Tape stop, last beat | Trance gate, syncopated |
| 9 | Vinyl brake | Gate eighths |
| 10 | Vinyl brake, last beat | Gate off-beats |
| 11 | Spin up | Gate triplets |
| 12 | Reverse halves | Gate quarters |
| 13 | Reverse tail | Fade in |
| 14 | Reverse last beat | Fade out |
| 15 | Reverse beats | Swell |
| 16 | Repeat halves | Swell tail |
| 17 | Repeat quarters | Swell halves |
| 18 | Repeat eighths | Swell beats |
| 19 | Triplet stutter | Stop tail |
| 20 | Triplet stutter, half bar | Cut last eighth |
| 21 | Sixteenth stutter | Cut last beat |
| 22 | Thirty-second roll, last beat | Cut second half |
| 23 | Build roll | Tremolo quarters |
| 24 | 3-3-2 chop | Tremolo eighths |
| 25 | Scratch | Tremolo triplets |
| 26 | Scratch, long and short | Plucks eighths |
| 27 | Scratch, second half | Plucks sixteenths |
| 28 | Double time | Scratch cuts |
| 29 | An eighth late | Transformer |
| 30 | Warble | Build |

## Weave

`openstudio.weave` (an effect) and `openstudio.weave_synth` (an instrument) hold a graph of other processors. The graph is a `plugin.Chain` in the processor's state, which is left out of the file for every other processor. Presets save it with the rest of the state, so a chain is shared as one `.ospreset` file.

Node 0 is the input (audio, the track's sidechain, notes), node 1 the output, and nodes from 2 are built-in or hosted plugins or key filters, which pass a key range transposed by up to 48 semitones. Cables into the same input add up, and each audio cable has its own gain from -60 dB (silent) to +12 dB. Every plugin has a bypass and a wet share. `Chain.connect` refuses a cable that would close a loop. A chain holds at most 32 nodes, 96 cables and 64 macro links, and no other chain.

Parameters 0 to 7 are the macros and carry the names the user gives them ("M1 Squash"). 8 is Output, and the effect adds 9, Mix. A macro moves any number of node parameters, each over its own range of knob positions and along a linear, slow start, fast start or smooth curve. A parameter belongs to one macro at most. Macros are automated and linked to controllers like any parameter; the parameters of a node are not automated on their own.

The interface thread compiles a chain to a list of steps in dependency order with every buffer and delay line it needs, then hands it to the audio thread, so nothing is allocated there. Plugins that stay in the chain keep running across an edit, with their tails. Where paths of different latency meet, the shorter ones are delayed to match (up to 16,384 frames), as are the notes and the dry half of each mix, and the processor reports the longest path to the host.

In the project, a plugin in a chain has its own `ProcessorKey` (`ChannelNode` or `EffectNode`), so its editor, presets and window work as they do outside. It follows the app's sandbox default; there is no choice per node.

The editor shows the graph over the macro knobs. Drag from one port to another to run a cable, drop it on a node to use the first port that fits, drag a node to move it, double-click a plugin to open it, and Alt-click a node or cable to remove it. The row under the graph sets the selected cable's gain, or the selected plugin's mix and bypass. A macro button names the macro and lists what it moves with the ranges and curves. Inside a plugin's editor the right-click menu of a control maps it to a macro.

The factory chains are Vocal Chop Shop, Parallel Drum Crush and Attic Tape under `Effects/Weave/`, and Shimmer Pad under `Instruments/Weave Synth/`.

## Grit

`openstudio.grit` is a clipper that hears transients. Tri-Squash already covers 3-band upward and downward compression, so this pack adds Grit instead. A stereo-linked fast follower (0.3 ms attack, 15 ms release) and slow follower (15 ms, 150 ms) track the input level. Their gap in dB, less 2 dB so a steady tone's ripple does not count, times Sensitivity, over 6 dB, is how much of a transient the current frame is (0 to 1). Punch (-12 to 12 dB) times that share is added to Drive: below zero hits pass through cleaner and keep their snap, above zero they are slammed harder than the body.

The driven signal is clipped at Ceiling (-18 to 0 dB) by Shape: Soft (tanh), Hard (a clamp) or Warm (tanh with the negative half clipping at 70% of the ceiling, then a DC blocker). Tone is a low-pass from 1 to 20 kHz that is bypassed fully open; there, Soft and Hard never pass the ceiling. The editor has two meters beside the in and out levels: Clip (the most the clipper took off in the last block) and Punch (the most drive transients got). The editor draws the clip curve at the body drive. Three presets live under `Effects/Grit/`: Drum Bus Grit, 808 Crunch and Slam Hits.

## Vocal pack

Three effects sit next to the pitch corrector for recorded vocals. None adds latency, and all three report live meters.

`openstudio.deesser` (De-esser) listens through a 4th-order Butterworth high-pass at Frequency (3 to 12 kHz). A stereo-linked peak follower (0.5 ms attack, Release 10 to 250 ms) tracks that band, and every decibel it sits over Threshold comes off, up to Range (0 to 24 dB). Mode picks where the cut lands. Split takes it off the band above a Linkwitz-Riley low-pass at Frequency (the input less that low band), so the two parts add back to the input untouched when nothing is cut and the body of the voice stays put; just above the split the low band's phase can add a few dB to the cut. Wide turns the whole signal down. Listen plays the detector band, to find the "s". The meters show input, gain reduction and output, and the editor draws the gain across frequency at full Range.

`openstudio.doubler` (Doubler) sums the input to mono into one delay line. Each of 2 to 4 Voices reads it at its own multiple of Delay (5 to 40 ms; the multiples are 1, 1.45, 0.72 and 1.9), swung by a slow drift (up to 1.5 ms at 0.29 to 0.53 Hz) and a faster wobble (up to 0.25 ms at 1.3 to 2.9 Hz) whose depth Variation sets. The moving read bends each voice's pitch a few cents and loosens its timing. Voices are panned hard left, hard right, then halfway, scaled by Width with a constant-power law, summed, high-passed by Low cut (20 to 1000 Hz) and crossfaded with the dry signal by Mix. Mix 1 is the doubles only, for a send. A changed Delay glides over 60 ms. The meters show the output's correlation and width.

`openstudio.rider` (Vocal Rider) reads the stereo level with a 40 ms mean-square detector. While it sits over Gate (-80 to -30 dB), the gain heads for the move that puts the level on Target (-40 to -6 dB), limited to Range (0 to 24 dB) either way. Under Gate, breaths and gaps, the gain holds. The gain glides in decibels over 3 s at Speed 0 down to 80 ms at Speed 1, so it rides phrases instead of pumping on syllables. Output trims after. The editor draws the settled gain curve (level out against level in) with the live input level, and the reduction meter shows any cut.

Each ships three presets under `Effects/De-esser/`, `Effects/Doubler/` and `Effects/Vocal Rider/`. The Vocal Chain group under `Effects/Vocal Chain/` is one preset per insert of a lead vocal, numbered in chain order: `1 Tune` (pitch corrector), `2 De-ess`, `3 Compress`, `4 Tone` (EQ) and `5 Double Send` (doubler at Mix 1, for a send track). These do not count towards each effect's own preset number.
## Formant Shifter

`openstudio.formant` (Formant Shifter) moves a voice's formants without moving its pitch. Formant runs from -12 to +12 semitones. Each channel goes into a delay line. With Pitch (-12 to +12 semitones) at zero it is read straight through; otherwise the pitch shifter's two crossfaded taps read it at the new ratio. Either way the result goes through a spectral envelope warp: a Hann-windowed short-time Fourier transform at a quarter-frame hop, with the envelope found by iterated cepstral smoothing ("true envelope"), so it sits on the harmonic peaks instead of sagging between them. Each bin is scaled by the envelope at the source frequency over the envelope at its own. The warp first puts back the envelope the pitch shift moved, then moves it by Formant, so pitch and formants stay independent.

The envelope's lifter follows the voice. Each frame finds its pitch period as the highest cepstral peak between 50 Hz and 1 kHz. A clear peak (over 0.1) sets the lifter to 0.3 of the period, between 1.5 and 4 ms. A low voice then gets a sharp first formant and a high voice's harmonics stay out of the envelope. Unpitched frames keep 1.5 ms. Boosts and cuts per bin stop at 24 dB.

Character is a gender macro over both: at +1 it adds 4 semitones to the formants and 5 to the pitch for a smaller voice, and at -1 it takes them off for a bigger one. The sums stay inside the Formant and Pitch ranges. Throat bends the warp below 1 kHz by `(f / 1 kHz) ^ (-0.35 x Throat)`, so +1 pulls a 500 Hz first formant down about 4 semitones and leaves the formants above 1 kHz where Formant put them. Mix crossfades with the dry signal, which is delayed to line up.

Mode picks the shifter window and transform frame. Quality uses a 40 ms window and a 2048-frame transform at 48 kHz: 960 + 2048 frames, about 63 ms. Low latency uses an 8 ms window and a 512-frame transform: 192 + 512 frames, about 15 ms, with a coarser envelope that cannot follow pitches under about 190 Hz. The reported latency is always the full delay of the current mode and does not move with the other settings. The editor draws a vowel's envelope as the input has it (faint, low) and as it leaves (tall) with the output's harmonics as stems, beside the live level meters. Four presets ship under `Effects/Formant Shifter/`.

## Plate

`openstudio.plate` is a dense, bright plate. The input is summed to mono, held back by Predelay (0 to 250 ms), band limited and smeared by four all-passes, then fed into a tank of two halves that cross-feed in a figure-8 (the topology Jon Dattorro published in 1997). Each half runs a swung all-pass, a delay, a one-pole Damping low-pass, a second all-pass and a second delay. The decay gain of each stretch follows from its length, so the impulse response falls 60 dB over Decay (0.2 to 20 s) at any sample rate; with Damping at 0 the measured fall is within 25% of the setting. Modulation swings each half's first all-pass by up to 24 frames at the 29.8 kHz tuning rate, 0.9 Hz, the two halves a quarter cycle apart. Seven taps per side spread over both halves set the stereo image, and Width blends it back to mono. Every feedback path flushes denormals, so a finished tail costs no more CPU than audio. The editor draws the decay over time and the tail's tone beside the level meters. Three presets live under `Effects/Plate/`: Vocal Plate, Snare Plate and Long Bright Plate.

## Spring

`openstudio.spring` models a spring tank of one to three springs (Springs). Each spring is a delay loop: the wave travels the spring and back (22 to 55 ms for the first spring, shorter as Tension rises), spreads out on the way through a cascade of 120 first-order all-passes at 48 kHz (the count scales with the rate) and loses a little at each end. The other springs, and the right side's springs, are 6% to 35% longer, so their echoes never line up. The all-passes have negative coefficients, which delay low frequencies more than high ones: every echo is a falling chirp, highs first, and each round trip smears it further. At full Drip (coefficient -0.75) a 6 kHz band arrives about 15 ms before a 300 Hz band on the first echo; at zero Drip the cascade is a plain delay and the spring a flat echo. The loop gain follows from the loop's mean length (the delay plus one frame per stage, the mean group delay of a first-order all-pass), so the tail falls 60 dB over Decay (0.3 to 8 s). Tone is a low-pass on the wet signal from 1.2 to 12 kHz. All six coils run in lockstep through each all-pass stage, so the stage loop vectorises. The editor draws the decay with a stem at each round trip, and the tone curve, beside the level meters. Three presets live under `Effects/Spring/`: Surf Drip, Dub Tank and Tight Box.

## Shimmer

`openstudio.shimmer` is a large hall with pitch-shifted feedback. Each side runs through four all-pass diffusers into an eight-line feedback delay network mixed by a Hadamard matrix (left feeds the even lines, right the odd ones). Size scales the lines (53 to 118 ms at 0.5) from 0.5 to 1.5 times, Modulation swings each line by up to 1.6 ms at 0.5 Hz on its own phase, and Damping is a one-pole low-pass in each line. Line gains follow from their lengths, so with Amount at zero the tail falls 60 dB over Decay (0.5 to 30 s). The wet signal of each side goes through the same two-tap delay-line shifter as the pitch shifter (an 80 ms window), by Pitch (+12, +7, +5 or -12 semitones), is band limited to 150 Hz to 7 kHz, soft clipped and fed back into the hall's input at up to 0.7 times Amount. Each trip through the hall shifts it again, so the tail climbs or falls in steps, and the band limit lets the shifted energy leave the loop. Freeze makes the lines lossless, shuts the input and the return, turns damping off and stops the swing on whole frames, so the hall holds its level. The editor draws the decay with a stem for each shifted step beside the level meters. Three presets live under `Effects/Shimmer/`: Octave Bloom, Fifth Halo and Sub Drift.

## Rotary

`openstudio.rotary` is a rotating speaker cabinet, made for the drawbar organ (whose own rotary stays built in) but usable on any source. The input is summed to mono, driven into a tanh by Drive (0 to 24 dB; 0 is a clean pass) and split at Crossover (200 Hz to 3 kHz) by a 4th-order Linkwitz-Riley pair: the highs feed the horn, the lows the drum. Each rotor is a delay line two mics read around a fixed 1.5 ms: Doppler swings the read point by up to 0.5 ms on the horn and 0.25 ms on the drum, and Amplitude dips the gain by up to 75% (horn) and 40% (drum) as the rotor turns away. The right mic sits Spread of half a turn behind the left, so Spread 0 is mono. Distance takes up to 60% of the amplitude swing away and lowers a high-cut on the horn from 14 kHz to 4.5 kHz. Balance fades the drum out above the middle and the horn out below it.

`Fast` is a plain switch, so it can be automated or MIDI-learned like a sustain pedal. Each rotor glides to its slow or fast speed (rotations per second) with its own ramp time constant (Horn ramp, default 0.7 s, and the heavier Drum ramp, 3 s), and brakes 1.4 times more slowly than it spins up. A saved or loaded Fast starts at full speed. The dry path reads a stereo line at the 1.5 ms centre, so Mix stays phase-aligned, and those 72 frames at 48 kHz are reported as latency. The editor draws both rotors' speed over 12 s (switched to fast at the start, back to slow halfway) and the crossover split at the current balance. Four presets live under `Effects/Rotary/`: Chorale, Full Spin, Growl Cabinet and Back Of The Room.

## Tremolo

`openstudio.tremolo` moves volume or pan with an LFO. Shape is Sine, Triangle, Square or S&H (a random value held for each cycle). Smooth turns the square's edges into ramps up to a quarter cycle long, and lets the held value glide for up to half a cycle; every shape also gets a 1 ms gain glide so hard edges never click. Depth sets how far the gain drops at the bottom of the cycle. In Tremolo mode the right channel's LFO runs Stereo phase of a cycle ahead (0.5 is opposite); Auto-pan mode pans by Depth times the LFO with a constant-power law (unity at the centre, +3 dB at the edges) and ignores Stereo phase.

Sync picks a note length from 1/64 to 2/1, with triplet and dotted values, or Off to run free at Rate (0.05 to 20 Hz). Synced, the cycle follows the song: at each block start where the song position moved (or playback started) the beat counter jumps to `position_beats`, so a seek or loop wrap lands on the right phase at once, and it runs on at the tempo between blocks and while stopped (120 BPM when the host gives none). Cycle 0 starts on beat 0, so a 1/4 sine peaks a quarter beat in. The editor draws the left and right gains over two cycles. Four presets live under `Effects/Tremolo/`: Amp Tremolo, Chop 1-16, Wide Pan 1-4 and Random Steps.

## Prism

`openstudio.prism` is the flagship wavetable synth: 370 parameters. Ids 0 to 142 are the original two-oscillator engine; everything after was appended, and with the new parameters at their defaults a patch renders bit for bit as before.

Oscillator C (ids 143 to 160) has the same 16 fields as A and B, plus its detune curve and range. A and B import their own wavetable files; C's `Imported` table plays A's file. The warp list gained Bend -, Asym (moves the cycle's midpoint), Quantize (10 bits down to 1), AM, RM and PWM (the cycle minus a shifted copy). Pulse squeezes the cycle into a narrowing pulse. FM, AM and RM read another oscillator: A hears B, B and C hear A. The filter types gained Low, High and Band Pass 24 (two 12 dB stages), Peak, Comb - (negative feedback), Formant (three vowel bands; the cutoff sweeps a, e, i, o, u) and Drive LP (a saturating four-stage ladder). Each filter also has Mix, Pan and Fat (saturation after the filter).

`A Route`, `B Route`, `C Route`, `Sub Route` and `Noise Route` send a source to Filter 1, Filter 2, Both or Direct. Both is the default and follows Filter Routing. In serial routing Filter 1 feeds Filter 2, so Filter 1 and Both match; in parallel each filter hears its own sources plus Both. A source routed to a switched-off filter passes dry. Sub Pan, Noise Pan, Noise Pitch (lowers the noise's sample rate by up to 8 octaves; 100% is the old white noise) and Noise Key Track complete the sources.

Every envelope has a Hold (0 to 5 s at full level after the attack) and Attack, Decay and Release Curves from -1 to 1: positive sags toward the segment's start, negative bulges toward its end. There are eight LFOs. Each has a Mode: Free (the old behaviour, restarting only with Retrigger), Trigger (restart at every note) or Envelope (one cycle, then hold its last value); a Delay before it starts, a Rise that fades it in, Smooth (up to 250 ms) and a start Phase. Macros 1 to 8 are matrix sources and destinations. The matrix has 16 rows. Each row has an Aux Source that multiplies the source, a Curve and Bipolar (reads 0 to 1 as -1 to 1). Sources are Env 1 to 4, LFO 1 to 8, Velocity, Key, Note Random, Mod Wheel, Aftertouch, Pitch Bend, the macros, Random (new each 16-frame block) and Constant. Mod Wheel and Aftertouch read the `Mod Wheel` and `Aftertouch` parameters, which a MIDI controller link can drive: the engine has no channel-pressure or CC events. Destinations cover each oscillator's position, warp, pitch, level, pan, detune and fine; sub and noise level and pan; each filter's cutoff, resonance, drive, mix and pan; LFO rates; the attack, decay and release of every envelope; amp and pan; distortion drive and the effect mixes; the FX filter cutoff; and the macros. Effect destinations are global, so they follow the newest sounding voice once per audio block.

Voicing adds Legato (mono modes keep the envelopes running; poly glides only out of a held note), Always Glide (mono glides into a fresh note from the last one), Glide Curve (0 is a steady slide, 1 eases in) and Master Tune (cents). The effect rack runs Hyper, Distortion, Flanger, Phaser, Chorus, Delay, Compressor, Reverb, EQ and FX Filter in that order. Hyper is Prism's own stack of drifting delay voices; Distortion Mode 0 plays the built-in Distortion Shape list, and the other modes (Tube, Soft Clip, Hard Clip, Diode, Fold, Sine Fold, Downsample, Linear Fold) are Prism's own shapers driven by Distortion Drive. Flanger, Phaser, Compressor, EQ (low and high shelves) and FX Filter forward to the built-in effects of the same names.

## Prism editor

Prism has its own editor instead of the generic tabbed knob grid (`daw/panels/param_editor/prism*.blood`, [picture](../site/src/assets/plugins/prism.webp)). The FL wrapper bar stays on top. Under it, a header holds the PRISM wordmark, the OSC, MIX, FX, MATRIX and GLOBAL page tabs, the preset name with previous and next arrows, and the master Level knob.

The OSC page puts one strip per oscillator (A, B, C) on the left: switch, table dropdown, octave, semitone and fine LCDs, a wavetable display, then Unison, Detune, Blend, Phase, Random, Pan, Level, Position, Warp mode and Warp. Sub and Noise sit under them. Filter 1 and Filter 2 sit on the right with their type, a response curve, routing buttons (A, B, C, N, S), Cutoff, Resonance, Pan, Drive, Fat, Mix and Key Track, plus the serial or parallel switch. Along the bottom are the eight macros, a tabbed source strip (ENV 1 to 4 with an attack-hold-decay-sustain-release graph, LFO 1 to 8 with a shape graph, VELO, NOTE) and the voicing box. MIX has a fader, pan and route per source and per filter, with each oscillator's unison spread. FX is the effect rack, MATRIX has 16 rows of source, aux source, amount, destination, curve and bipolar, and GLOBAL has tuning, velocity, voices, the pitch envelope and the wavetable file buttons.

Every control looks its parameter up by name in the running instance's parameter list, never by id. A name the instance does not have keeps its place but shows only a dimmed label, and a strip whose switch is missing is dimmed as a whole, so the editor works with older or newer Prism parameter lists. Controls reuse the generic editor's knobs, LCDs, dropdowns and switches and write through the same edits, so undo, automation clips, MCP edits and presets behave as they do elsewhere.

The displays draw one cycle of the table at the current position with the next frames stacked faintly behind it, the filter's analytic response at a 48 kHz preview rate, the LFO shape and the envelope. They read the committed project state, so the picture moves when a knob drag is released, not during it. The wavetable display shows the unwarped frame, and the Imported table shows the first built-in table, as it plays while no file is loaded. A filter's route buttons expect each source's Route choices to be labelled "Filter 1", "Filter 2", "Both" and anything else for neither (such as "Direct"); the MIX page shows every route as a plain dropdown either way.

## Editor layouts

A built-in's editor is a `layout.LayoutSpec` from its `layout.blood`: tabs of titled sections, each a list of rows. A row holds parameter controls by name and pictures that redraw from the current values. A processor without one gets `auto_layout`, which groups parameters by the first word of their names. Tests check that every layout places each parameter once and that every instrument has a layout of its own with at least one picture.

The pictures are:

| Item | Draws | Used by |
| --- | --- | --- |
| `envelope(prefix)` | the ADSR shape of `{prefix}Attack` to `{prefix}Release` | most synths, Sampler, Drum Pads |
| `curve(draw)` | a filled curve the processor computes, such as `filter_curve` or `fall_curve` | filter responses, pitch drops, decays, grain windows |
| `analyzer(draw)` | a curve over the live spectrum | EQ |
| `crossovers(draw, splits)` | a band split over the live spectrum, with a handle at each crossover parameter `splits` returns; a drag stays between the neighbouring crossovers | Multiband Dynamics |
| `wave(draw)` | one cycle around a centre line, from `wave_curve` or `cycle` | oscillator shapes, the Tri Osc mix, the FM operator pair, LFOs, pitch envelopes |
| `frames(draw, oscillator)` | the frames of a wavetable in perspective with the playing one lit, over a rail that marks the position | Wavetable |
| `steps(draw)` | a step strip: a bar per step at its note, lit when on, with accent dots and slide ties; steps past the length are dimmed | Step Bass |
| `keys(draw)` | a keyboard strip with shaded zones and marked keys (`KeyMap`, `KeyMap.around` for a root key) | Drum Synth, Drum Pads, Sampler, Grain Cloud, Loop Slicer, Atlas layers |
| `editable(curve)` | a breakpoint curve kept in the blob, drawn on by clicking: a click moves the nearest point within 4% or adds one, an Alt-click removes one, and the end points keep their `x` | Reelcut |
| `sample(draw)` | the loaded sample's peaks with start and end markers, a loop bar, a direction flag and a highlighted region | Sampler, Grain Cloud |
| `meters(set)`, `gain_meters(count)` | level, gain reduction and stereo meters, or the bars of a gain readout beside a picture | effects |

Effects draw what they do to a signal with these:

| Item | Axes |
| --- | --- |
| `transfer` | Level in against level out, -60 to 0 dB, with the unity line and a dot at the live input level |
| `response` | Log frequency 20 Hz to 20 kHz, with decade guides |
| `timeline` | A shape over time, with quarter guides |
| `taps` | Separate stems, one per pair of points |
| `shape` | Sample in against sample out, -1 to 1, with centre lines |

Picture functions are plain functions of `layout.Values`, which reads parameters by id, so they stay cheap to redraw on every change. `choice_of` maps the value of a choice to a shape. `daw/plugin/display` holds curves that the effects share. The widgets behind the pictures are in `daw/blood-kit` and take their colors from the theme. `Theme.for_pictures` keeps lines at a 3:1 contrast on the picture background. Pictures follow a knob or fader while it is dragged, and the project takes the value on release.

The editor packs a page's sections into rows (`layout.pack`):

- Sections go left to right at their natural width. A row may run up to 12 % past the page if its sections squeeze toward their narrowest to fit.
- Every row fills the page width. The spare width goes to sections with pictures, or to all of them when none has one.
- Sections in a row share its height. Pictures span their section's width and grow up to twice their height to fill it.
- A small section without a picture, such as an output fader, stacks into a side column of the row above instead of starting a row of its own.
- Controls in a section sit on one grid, so knobs line up from row to row. A dropdown or a long switch takes two columns; a dropdown whose choices have at most 5 characters takes one.
- The controls of a row are centred in one band, so the names under a dropdown, a fader and a knob share a line and so do the values.

A page is as tall as its rows, and every tab of an editor gets the height of the tallest one, so the tab strip stays put when the page changes. When the window has less room, the page scrolls. The wheel scrolls the page also over a knob or fader. Hold Ctrl, Alt or Command, or focus the control with Tab, to turn it instead. A test draws every built-in in a 900 point window and fails if a page other than Slicer's slices or Filament's Motion has to scroll.

Labels lose their section's prefix and are shown in sentence case, with acronyms and proper names kept. A hosted plugin's names keep their own case. `param("Carrier source").label("Source")` sets a label by hand, and `.unit(":1")` adds a unit to the value of a parameter that has none. Neither changes the parameter's name, which presets, automation and the MCP tools use. In a built-in, an instrument's output level is a fader and an effect's output is a knob, with Mix last.

An editor whose colors are part of its identity declares an accent in its `LayoutSpec`, as Prism does. Every theme has its own version of that accent, and `Theme.with_accent` puts it in place of the theme's and gives the surfaces its hue at the theme's lightness. Text, meters and warnings stay the theme's. A test checks the contrast in all of them.

`blood test param_editor` checks that every built-in page fills its rows and leaves no small section on its own. [daw/panels/param_editor](../daw/panels/param_editor/README.md#pictures-and-speed) says how to draw every tab of every built-in into a PNG file.

## Wavetable

`openstudio.wavetable` is a lighter wavetable synth than Prism: 102 parameters, two oscillators. Ids 0 to 80 are the original synth and the rest were appended, so a patch that leaves the new ones at their defaults renders bit for bit as before. Each scans one of ten built-in tables of 16 frames, crossfading between neighbouring frames. Every frame is generated from a formula (harmonic amplitudes, or a shape sampled at eight times the frame size and analysed with a real FFT) and stored as eleven band-limited copies, one per octave. A voice reads the copy whose top harmonic stays below Nyquist for its fastest unison copy, so a saw at C8 keeps its off-harmonic energy near -50 dB (a test checks below -30 dB). The tables are built once and shared by all instances. The audio thread only reads them.

An oscillator can also play the user's own file: `Imported` swaps its table for a WAV cut into 2048-sample frames (Serum's layout, up to 256 frames), and a file shorter than one frame is a single cycle. `daw/plugin/wavetable_file` reads the files for both this synth and Prism. `Imported` is a switch of its own and not an eleventh table, because a longer table list would move every saved Table envelope.

Each oscillator has one warp (`warp.blood`): Bend + reads the ends of the cycle faster and its middle slower, Bend - does the reverse, Sync runs the cycle faster than the note and restarts it with every period, Mirror plays it forwards then backwards, and FM bends its phase with the other oscillator, which has to be on but can sit at level 0. When both FM warp, each hears the other before its own FM, since a loop of the two turns to noise at higher amounts. Mirror reads a folded, band-limited copy of each frame made with the table. Sync and FM run both oscillators at twice the rate and bring them down through a 64-tap low pass (`decimator.blood`), which delays them by a third of a millisecond. Around a restart Sync fades from the run it cuts off to the one it starts, over 2.5 of those samples each side. FM's depth and the modulator's harmonics are held back by the modulator's steepest slope. Warps also read denser versions of the high copies. The tests hold off-harmonic energy from C3 to C8 below -50 dB for Sync, Mirror and FM, and -44 dB for the bends. An oscillator without a warp takes none of these paths: patches with no warp and no second filter have a loop of their own.

Each oscillator has up to eight unison copies spread across Detune (cents) and the stereo field; Blend sets how loud the outer copies are against the middle. A sub (sine, triangle or square, one or two octaves down) and one-pole coloured noise join them. The mix runs through Drive (a tanh blend) into the shared state-variable filter as low, high or band pass; the 24 dB slope adds a second, unpeaked stage. A second filter with the same controls runs after the first or beside it (Filter Routing). Env 1 is the amplitude, Env 2 is free and drives both filters' Env Amount, and Env 3 is free. Two LFOs, tempo-synced through the shared note lengths, velocity, key and a per-note random value feed an eight-slot matrix, evaluated every 16 frames. Poly, Mono and Legato modes glide over Glide milliseconds; the mono modes keep the last held key, as Xenology does. Notes carry their fine pitch, and pitch bend is kept per channel with channel 0 as the master, as MPE does; the engine itself only sends bend on channel 0 today.

The editor draws each oscillator's current frame from the shared tables, the filter response, both envelopes and each LFO's shape, and lays the matrix out as a grid of Source, Destination and Amount rows. The table display is a `frames` layout item: the table's frames stacked in perspective with the playing one lit, over a rail that marks Position. Each oscillator page also has a row to load or clear its file.

## Plugin hosting

| Format | Package | Platforms |
|--------|---------|-----------|
| CLAP | `daw/host-clap` | macOS, Windows, Linux |
| VST3 | `daw/host-vst3` | macOS, Windows, Linux |
| Audio Unit (v2 API) | `daw/host-au` | macOS |

[daw/hosting/README.md](../daw/hosting/README.md) lists the packages below them, shows how to call them and has the measured costs. `daw/hosting` scans every format, caches the result and makes plugins. There is no C in between: the packages declare the layouts of the CLAP and VST3 headers themselves.

### Folders

| Format | macOS | Windows | Linux |
|--------|-------|---------|-------|
| CLAP | `~/Library/Audio/Plug-Ins/CLAP`, `/Library/Audio/Plug-Ins/CLAP` | `%COMMONPROGRAMFILES%\CLAP`, `%LOCALAPPDATA%\Programs\Common\CLAP` | `~/.clap`, `/usr/lib/clap` |
| VST3 | `~/Library/Audio/Plug-Ins/VST3`, `/Library/Audio/Plug-Ins/VST3` | `%COMMONPROGRAMFILES%\VST3`, `%LOCALAPPDATA%\Programs\Common\VST3` | `~/.vst3`, `/usr/lib/vst3`, `/usr/local/lib/vst3` |
| AU | Every registered component of type `aufx`, `aumf` or `aumu` | none | none |

`CLAP_PATH` and `VST3_PATH` add folders, separated like `PATH`, and are searched first. Folders are walked up to six levels deep, and bundles are not entered.

### Scanning

Loading a plugin runs its code, so a broken one could crash the app. The scan therefore starts `melorrhagia-plugin-host` for each plugin file. It loads the file, writes the plugins it found as JSON and exits. A child that crashes or takes longer than 30 seconds is killed, and the file is listed as failed with the reason. Audio Units are listed in process, since listing asks the system without loading any unit.

A file that failed to scan stays in the cache with its reason and is not loaded again, so a broken or crashing plugin is skipped on every later start. It is retried when its modification time changes (an update or reinstall) or when the user presses Rescan. This is the blocklist; there is no separate list to edit.

Results go to `plugin-cache.json` in the config directory (`MELORRHAGIA_CONFIG_DIR` overrides it), keyed by path and the newest modification time inside the file or bundle. At startup the app builds its list of plugins from the cache alone, then scans in the background and swaps in the new one. Only new or changed files are loaded. Instances that failed because their plugin was missing are retried after the swap. Options > Plugins lists what was found and what failed, and Rescan scans every file again.

Each plugin also gets a category from what it reports: the first VST3 subcategory that is not a role or channel layout (`Fx|Delay` gives "Delay"), the first such CLAP feature (`pitch-shifter` gives "Pitch shifter"), and for Audio Units the component type (Instrument, Effect or Music effect), since the system has nothing finer. Options > Plugins lists plugins per format, sorted by vendor, then category, then name, with columns for vendor, category and kind. The add-instrument menu in the channel rack and the add-effect menu in the mixer list the built-ins first, then a submenu per format with a submenu per vendor.

The cache layout has a version. An older cache is ignored and every file is scanned again once.

### Ids, state and parameters

| | CLAP | VST3 | AU |
|--|------|------|----|
| Id | `clap:` + plugin id | `vst3:` + class id in hex | `au:` + type, subtype and maker codes, such as `au:aufx:dely:appl` |
| Blob | the plugin's state stream | `OSV3`, component state length, component state, controller state | the class info property list |
| Parameter values | the plugin's own plain values and ranges | stepped parameters use whole steps from 0 to the step count; continuous ones use the normalized value | the unit's own values and ranges |

Ids never contain the install path. A project saved with a plugin finds it again after the plugin is reinstalled, updated or moved between the user and system folders, as long as the vendor keeps its CLAP id, VST3 class id or AU codes, which they do across versions. The path is only used to load the file and comes from the latest scan.

Hidden parameters are left out, and read-only ones too for VST3 and AU. VST3 list parameters become choices with the plugin's names. Saved parameter values are applied after the blob is restored. CLAP and VST3 processors get them again with the first block.

### Events, latency and threads

Notes reach plugins with their sample offsets: CLAP note events (or MIDI for plugins that only take MIDI), VST3 note events and AU MIDI events. All notes off becomes a CLAP note off that matches every key, MIDI all notes off for MIDI-only CLAP plugins and Audio Units, and a note off per held key for VST3. Pitch bend becomes MIDI pitch bend for MIDI-only CLAP plugins and Audio Units and a CLAP tuning expression (in semitones, at the built-in 2 semitone range) for CLAP note plugins. A VST3 plugin gets it as a change of the parameter that it maps to pitch bend, and not at all if it maps none. A note's fine pitch, in cents, reaches CLAP note plugins as a tuning expression right after the note on, keyed by the note's port, channel, key and note id, in semitones and added to the current bend. When the bend moves, held notes with a fine pitch get their own tuning expression after the channel-wide one, so they stay detuned. VST3 plugins get it as `NoteOnEvent.tuning` in cents. MIDI-only CLAP plugins and Audio Units get the plain key: MIDI 1.0 can only detune one note through a per-note pitch bend on its own channel, which needs the plugin in MPE mode, and the host cannot tell whether it is. A note's expression reaches CLAP note plugins as tuning (added to the fine pitch and the current bend), pressure and brightness expressions, and VST3 plugins as tuning and brightness note expressions and poly pressure events. Parameter events are sent at their offsets too. Latency is read once at activation. Hosted processors return `false` from `realtime_safe`.

Tempo, time signature, play state and song position reach every plugin with each block: a CLAP transport event, the VST3 `ProcessContext`, and for Audio Units the host callbacks (`kAudioUnitProperty_HostCallbacks`: beat and tempo, musical time location, transport state 1 and 2), which read a lock-free clock the processor updates before each render. Tempo-synced delays and arpeggiators follow the song. Loop points are not reported, so plugins see no cycle.

Plugins are created for one sample rate and block size. When the audio device changes either, every instance is made again. Before the old instance goes, its state is saved, and the new one starts from that state instead of the last project save, so a preset picked in the plugin window survives the change. A later project change of processor or blob wins over the carried state.

The processor and controller of one instance share the plugin object. Plugins are created and closed on the interface thread. The engine only marks one that it no longer plays.

### Plugin windows and edits from them

The parameter editor has a Plugin window button when the plugin has an editor. It opens the plugin's own editor; the knobs stay as the fallback. It goes into a separate window owned by the host, for all formats and on all systems. On Windows and Linux that has only been tried with our own test plugins.

On macOS the window floats above the main window while the app is in front, and lies right above it, under other apps, when it is not. It goes away while the app is hidden or its window minimized, and comes back after. On Windows it belongs to the main window and stays above it. On Linux it is a window like any other.

With the typing keyboard on, the keys that play notes also work in these windows on macOS, unless a text field of the plugin has the keyboard or Cmd, Ctrl or Option is held. All other keys go to the plugin.

While an editor is open, an idle timer runs every 16 ms (every 250 ms otherwise). It serves the plugin's timers, resize requests and closed windows, then reads the parameter changes the plugins made themselves. A change between a gesture's begin and end becomes one edit when the gesture ends. A change outside a gesture is recorded after it has been still for 300 ms. Either way the edit lands in the project and in undo. When the project changes a value, the host tells the plugin, so its editor follows undo and the knobs.

### Sandbox

A hosted plugin can run in a helper process on macOS and Linux, so its crash does not end the app. It is off by default. The slot menu of an effect and the channel menu of an instrument have a "Run sandboxed" submenu (default, on, off), saved as `sandbox` in the project and left out when it follows the default. Options > Plugins sets the default for every plugin without a choice, saved as `sandbox_plugins` in `settings.json`.

The helper is `melorrhagia-plugin-host`, one process per plugin instance. `daw/hosting/sandbox` holds both ends:

- Audio goes through a ring of 8 blocks in shared memory. The audio thread writes the block's input, events and transport, raises a counter to publish it, and waits for the counter the helper raises when it is done. Either side spins for up to 30 microseconds, then sleeps on the counter: a futex on Linux, `__ulock_wait` on macOS. It takes no lock and allocates nothing. The reply is used in the same block, so the sandbox adds no latency.
- The helper renders on a realtime thread: a time constraint policy on macOS, `SCHED_FIFO` on Linux. Linux grants that only to users with an `rtprio` limit; without it the thread runs at normal priority and more blocks can be late.
- The renderer gives every processor of a callback the same deadline, 70% into the time the callback's audio plays, so the waits of several sandboxed plugins do not add up. A block that misses it is silent, the callback counts as an xrun, and later blocks do not wait until the helper has caught up. Note offs and parameter changes of skipped blocks are kept; note ons are dropped. An offline render waits up to 30 seconds for each block instead.
- State, value texts, the editor and the plugin's own parameter changes go over the helper's standard input and output as JSON, on the interface thread.

When the helper ends, or finishes no block for 5 seconds, the plugin counts as crashed. It plays silence, and its mixer slot, channel row and editor show "Crashed: reload" with the reason in the tooltip. The project is not touched. The helper sends the plugin's state at most 3 seconds after it changed, and Reload starts a new helper from the last one, so at most the last few seconds of edits made in the plugin's own window are lost. Saving the project while a plugin is down saves that last state too. An export or bounce in which a sandboxed plugin crashes fails instead of writing a file with a gap.

The plugin's editor is a window of the helper process, since a view cannot be embedded across processes. It opens from the same button, and stays with the main window as described above. The helper sends the notes that are typed there to the app.

Windows has no sandbox: the choice is kept in the project and the plugin runs in the app.

Each instance costs a process and a few microseconds per block, most of it the system waking the helper. [The README](../daw/hosting/README.md#the-sandbox) has the numbers.

### Testing

```sh
blood test native host host.clap host.vst3 host.au hosting
daw/hosting/run.sh            # hosts real plugins, about 20 seconds, windows open for a moment
```

The tests need no installed plugin. A small synth, built as a CLAP and as a VST3 plugin, runs in a real helper process and crashes, hangs and fails to load there. On a Mac, Apple's units are hosted too.

`blood test daw/project/hosted -k "through an export"` renders projects through an export with the clack example plugins (`clack-plugin-polysynth.clap`, `clack-plugin-gain.clap`), the VST3 SDK examples (`note-expression-synth.vst3`, `adelay.vst3`, `again.vst3`) and Apple's DLSMusicDevice and AUDelay. Point `MELORRHAGIA_TEST_PLUGINS` at a folder with the plugin files. Without it the test covers Apple's units only.

`MELORRHAGIA_OPEN_PLUGIN=<processor id>` makes the app add that plugin on start, as an instrument channel or as the first effect on insert 1, and open its editor: the plugin's own window, or the parameter editor for a built-in. It is for demos and screenshots.

### Support matrix (macOS)

| | CLAP | VST3 | AU |
|--|------|------|----|
| Found in | `~/Library/Audio/Plug-Ins/CLAP`, `/Library/Audio/Plug-Ins/CLAP`, `CLAP_PATH` | `~/Library/Audio/Plug-Ins/VST3`, `/Library/Audio/Plug-Ins/VST3`, `VST3_PATH` | the system component registry (both Components folders, and app extensions) |
| Scan | child process, 30 s timeout, failures cached | child process, 30 s timeout, failures cached | in process, listing only, no plugin code runs |
| Instruments, notes, pitch bend | yes | yes, bend only if the plugin maps it | yes, as MIDI |
| Note fine pitch | yes, tuning expression (not for MIDI-only plugins) | yes, note on tuning | no |
| Per-note bend, pressure, timbre | yes, tuning, pressure and brightness expressions (not for MIDI-only plugins) | yes, tuning and brightness expressions, poly pressure | no |
| Effects, stereo in and out | yes | yes | yes; units without stereo float fail to load with the reason |
| Parameters, automation, edits from the plugin window | yes | yes | yes |
| State in projects and presets | yes | yes | yes |
| Tempo and transport | yes | yes | yes |
| Plugin window | yes | yes | yes, Cocoa view or the generic view |
| Sample rate or block size change | recreated with state kept | same | same |
| Headless MCP renders | plugins in the app's scan cache | plugins in the app's scan cache | every unit |
| Covered by tests | clack example plugins, when `MELORRHAGIA_TEST_PLUGINS` is set | VST3 SDK examples, when `MELORRHAGIA_TEST_PLUGINS` is set | Apple units, always |

No commercial plugin has been tested in this repository, since none can be installed on the test machine. The paths commercial plugins rely on (scanning from the standard folders, path-free ids, state chunks, tempo, editor windows) are the ones the tests above cover with the SDK examples and Apple's units.

## Limits today

- Stereo only. CLAP and VST3 plugins with a second input get the sidechain. Audio Units get none.
- A track has one sidechain key, the sum of its sidechain sends. FL lets each plugin pick which sidechain input it listens to; Melorrhagia feeds the same key to every keyed effect on the track.
- Windows of third-party plugins float over the main window instead of sitting inside it. The editors of the built-ins are panels.
- The typing keyboard plays in the windows of third-party plugins on macOS only. On Windows and Linux every key goes to the plugin.
- A page in a web view does not say whether one of its text fields has the keyboard, so a plugin made with one keeps all its keys and the typing keyboard does not play there. Another plugin that draws its text fields itself may not say it either. Such a field misses the letters that play notes while the typing keyboard is on. Turn it off with Cmd+T to type there.
- A CLAP plugin that opens a floating window of its own keeps its keys and its place among other windows.
- No MIDI CC is sent to plugins, Audio Units and MIDI-only CLAP plugins play notes without their fine pitch or expression curves, VST3 plugins bend only if they map MIDI pitch bend to a parameter, and plugin output events other than parameter changes are dropped.
- Plugins are tested on macOS only. On Windows and Linux only our own test plugins were loaded, in CI.
- A plugin that crashes after it was scanned, while it plays or in its editor, takes the app down with it unless it runs sandboxed. The sandbox is off by default and missing on Windows. Audio Units are not loaded during the scan at all, so without the sandbox a unit that crashes when opened takes the app down the first time it is added.
- Audio Unit v3 app extensions are opened with the synchronous `AudioComponentInstanceNew`, which runs them out of process and can stall the UI while they start. Only version 2 units have been tested.
- Audio Unit categories are the component type only. Generators (`augn`) and MIDI processors (`aumi`) are not listed.
- A plugin that shows a licence or activation dialog while it is scanned hits the 30 second timeout and is listed as failed until Rescan.
- Headless MCP sessions read the app's scan cache and do not scan, so a CLAP or VST3 plugin installed since the app last ran is missing there until the app scans it.
- Effect mix changes apply on release through a recompile. There is no live mix command.
