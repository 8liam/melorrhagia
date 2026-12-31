# Features

What each part of Melorrhagia does. For the short version, read the [README](../README.md). For the keys, read [shortcuts.md](shortcuts.md).

## Sample browser

- Add sample folders with "Add folder" or by dropping them on the browser. They stay there between launches.
- WAV, AIFF, FLAC, MP3 and Ogg files show up in a folder tree, scanned in the background. Search by name.
- Built-in Packs, 30 files: drums, tuned 808s, percussion, effects, bass and synth one-shots, and three 140 BPM drum loops. The pitched sounds have their root note in the filename.
- Click a file to hear the first 5 seconds and see its waveform. Alt+click (Opt+click on a Mac) plays it to the end, and Shift+Up and Shift+Down step through files.
- A row shows the root note or key and the tempo of a sound, such as "E1" or "Am 140". A note or tempo in the file name goes before a measured one. When the measurement is not certain, the row shows nothing.
- Sounds are measured in the background after the scan, one at a time while a song plays, and only once per file. Files longer than 90 seconds are left out.
- "Fits the song" shows only sounds in the key of your notes or a related one, with a tempo within a few percent, half or double. The menu beside it picks a kind, such as kicks, 808s and basses, or loops.
- Drag a sample onto the channel rack or the playlist, or press Enter to swap it into the selected channel. A sampler gets the root note of the sound when it is known, so it plays in tune. A channel whose notes were written for an untuned sound keeps its root.

## Panels

- The channel rack, piano roll, mixer and the other panels float over the playlist. Drag one by its title bar, also between the controls in it, and size it at any edge or corner.
- An edge that comes within 10 points of the border of the workspace or of another panel sticks to it, and a line shows where. Panels stick side by side, and next to each other they also line up.
- Drag a panel until the pointer is at the left or right border and let go: it fills that half, or a quarter near a corner. Drag it away and it has its old size again, until you close the project.
- Hold Opt (Alt) while you drag to place a panel freely. Esc during a drag puts it back.
- A part of the title bar always stays in reach, also after the window gets smaller.
- Editors of the built-in instruments and effects open as panels too, as many as you like. Each keeps its place and size until you close the project. That is not saved in the project and is no undo step.
- Tab goes through the open panels, also the editors.
- The project saves which panels are open and where they are. Moving, sizing, opening or closing one is no undo step, and it alone does not make Melorrhagia ask you to save. The new layout goes into the file with your next save.

## Channel rack

- A new project starts with Kick, Clap, Hat and Snare from Packs. Turn on some steps and press Space.
- Click or drag across steps to turn them on, right-click to erase. Patterns start at 16 steps; drag the "Steps" number to change the length.
- Each channel has mute, pan, volume and a mixer track. Solo, clone, delete, rename and reorder channels, and copy, paste or shift their steps.
- Give a step a chance to sound: pick Chance in the graph editor (Cmd+K) and drag its bar. A pad under 100 % is faded and filled up to its chance.

## Piano roll

- Draw, paint, delete, select, slice, mute and zoom tools.
- Drag either end of a note to change its length. Selected notes change together. Hold Opt (Alt) to ignore the grid.
- Velocity lane, quantize, legato, octave shifts, copy and paste.
- Pick Chance in the lane below the notes to set how often a note sounds, from 0 to 100 %. Dragging one selected note sets all of them. Notes under 100 % are thin, with a line along the bottom as long as their chance.
- Each repeat of a pattern rolls the dice anew, but the same way on every play, so an export matches what you heard. Moving a clip rolls it differently, splitting it does not. Pieces of a chopped note roll one by one, and a MIDI export holds only the notes that sounded.
- A sample plays at its own pitch on C4 and is repitched on other keys.
- Click the on-screen keys to audition, or turn on the typing keyboard (Cmd+T) and play from your computer keys. They also play while the editor of a plugin is in front, and on macOS in the windows of third-party plugins. The editor of an instrument plays that instrument.

## Playlist

- Draw pattern clips, or drag patterns in from the list on the left.
- Drop a sample on a track to place it as an audio clip with its waveform. When a loop has another tempo than the project, a notice offers to stretch it. Nothing is stretched before you press "Fit to song".
- Move, slice, mute and duplicate clips. Mute whole tracks.
- Drag an audio clip's top corners for fades and the bar in the middle of its top edge for gain. Alt+drag slides the audio inside the clip.
- The menu in the top-left corner of an audio clip has fade curves, reverse, pitch shift, time stretch and consolidate. A clip can detect its tempo and follow the project's.
- Drag either end of a clip to resize it. A pattern clip longer than its pattern repeats it.

## Mixer and effects

- A master and 32 inserts, each with a fader, pan, mute, solo and peak meters. Route an insert to the master or into another insert.
- 10 effect slots per insert, with bypass and a dry/wet mix.
- Built-in effects: 7-band EQ, compressor, limiter, gate, filter, distortion, reverb, delay with tempo sync and ping-pong, chorus, flanger, phaser and a stereo tool.
- Mastering and character effects: multiband dynamics, Tri-Squash, loudness maximizer, soft clipper, transient shaper, Tape, Ducker, Grit, Rotary, Tremolo, Dust Deck, Undertow, Grain Haze, and Plate, Spring and Shimmer reverbs.
- Speaker check: hear the mix as on a phone, a laptop, loose earbuds or in mono. Click the output meter in the toolbar, or Spk on the master strip.
- Reference track: load a finished song and switch between it and yours with Shift+F9 or Ref on the master strip. It plays as loud as your song, from a start you choose, and is saved with the project.
- While either changes what you hear, the output meter says so in a wet band. Exports, stems, bounces and the loudness meter never have it.
- Vocal effects: pitch corrector, pitch shifter, formant shifter, vocoder, de-esser, doubler and vocal rider, with a Vocal Chain preset group.

## Instruments and presets

- Stack, a four-oscillator synth for leads, plucks and pads, with hyper-saw stacks, two filters, a modulation matrix, a tempo-synced arpeggiator and its own effects.
- Prism and Wavetable, two wavetable synths, and Xenology, a four-partial workstation synth.
- Hex FM (six operators), Tines (electric piano), Drawbar (tonewheel organ with rotary speaker), Bellwood (modal mallets and bells), Strand (plucked and bowed strings), Thump (808 and sub), Step Bass (with a 16-step sequencer), Grain Cloud (granular) and Filament (additive, resynthesizes audio files).
- A three-oscillator synth with unison and glide, a kick and 808 synth, a drum synth with one sound per key, an FM synth and a simple starter synth.
- A sampler with envelopes and looping. Drag any audio file onto its channel row; the project keeps the file with the song.
- Loop Slicer, Drum Pads (16 pads with velocity layers) and Atlas (SFZ and SF2 multisamples).
- Every built-in instrument has factory presets, as do most effects. Save your own as `.ospreset` files.
- Knob changes are heard live, and each knob drag is one undo step.

## Plugins

- CLAP and VST3 plugins are found in the standard folders, plus Audio Units on macOS. They appear next to the built-ins, grouped by format and maker.
- Each plugin is scanned in a separate process, so a broken plugin cannot crash the scan. Add > Manage plugins lists what was found and rescans on request.
- Run a plugin in its own process on macOS and Linux, so a crash only silences that plugin and a click on its slot reloads it.
- Open a plugin's own window, or use the generic knob editor. On macOS the window floats above the app and goes away with it.
- A project keeps the settings of plugins you don't have, so it still works on a machine that has them.

## Automation

- Right-click a mixer fader or pan knob, a channel's volume or pan, any instrument or effect parameter, or the tempo display, and choose "Create automation clip". Sample channels can also automate pitch.
- Edit the envelope point by point, with single curve, hold, smooth or stairs segments.
- Move, resize, slice and duplicate automation clips like pattern clips.
- Built-in synths and effects ramp gain, output, makeup, mix and cutoff changes over 10 ms, so automation does not click.

## Recording

- Play the selected channel from a MIDI controller, with velocity and sustain pedal.
- Right-click a control and choose "Link to controller..." to drive it from a MIDI knob, fader, note or pitch bend.
- Arm recording to capture MIDI and typing-keyboard notes into the current pattern, with an optional one-bar count-in and note quantization.
- Turn on "Wait for input" and Play waits for your first note, which becomes the start of the recording. Stop calls the wait off. A recording that starts with a note has no count-in. When audio is recorded too, the input opens on that note, so the song may begin a moment later.
- "Blend recording" is on at first: a new pass adds its notes to the pattern. Turn it off and each pass replaces the notes of the channel you play, in the time the pass runs over. A pass in which you play nothing removes nothing. Either way one undo takes the whole recording back.
- Turn on "Step editing", open the piano roll and stop the song: each note or chord you play is written at the step cursor, as long as the snap, and the cursor moves on. Right or `.` leaves a rest, Left goes back, Backspace deletes the last step, and a click on the ruler puts the cursor there.
- The pitch wheel is recorded. Instruments get it as the bend of each note that sounds. A sample channel gets it as the "Channel pitch" envelope of the pattern, which plays in Song mode.
- Record audio input as a WAV take on the playlist.
- Choose the output, input, sample rate, buffer size and MIDI ports in Options > Audio and MIDI settings.

## Transport

- Pattern mode loops the current pattern. Song mode plays the playlist.
- Tempo from 10 to 522 BPM, with three decimals. Metronome, song position, snap settings and a CPU meter in the toolbar.

## Projects and export

- Projects are `.osp` files. Save, save as, save a numbered new version, and reopen one of the last 10 projects.
- Projects point to your samples instead of copying them. A moved sample is looked for next to the project and in your browser folders.
- Open FL Studio `.flp` projects as new projects. FL plugins become the nearest built-in, and a notification lists what did not carry over. See [docs/flp-import.md](flp-import.md).
- Undo and redo up to 500 steps.
- The History panel (Shift+F6) lists those steps by name, such as "Add 4 notes in Pattern 2". Click one to go there in one move. Undone steps stay in the list, dimmed, until your next edit. Steps that an AI client made over MCP carry the mark "AI".
- The Notes panel (Shift+F7) holds free text that is saved in the project: lyrics, ideas, credits. It is the same text as in Settings > Info. Undo takes back a line or a run of typing at a time. A `.flp` project brings its comments along.
- Export the song, a selection or one file for each mixer track to WAV (16-bit, 24-bit or 32-bit float), FLAC, MP3 or Ogg, in the background with a progress bar. Export notes to a MIDI file, or the project with its samples to a zip package.
- An edited project is backed up every 5 minutes to the `autosave` folder in the config directory, which keeps the last 10. Your own file is never touched. After a crash, Melorrhagia offers to open the latest backup. It opens as an unsaved copy, so quitting asks whether to save it.
