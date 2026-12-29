//! FL Studio projects built event by event: the songs of the importer's tests, and songs with what
//! those leave out.

use crate::random::Random;

// Event ids and scales of the format, as `crates/project/src/io/flp/config.rs` has them.
const CHANNEL_ENABLED: u8 = 0;
const NUMERATOR: u8 = 17;
const BEAT: u8 = 18;
const CHANNEL_TYPE: u8 = 21;
const ROUTED_TO: u8 = 22;
const CHANNEL_NEW: u8 = 64;
const PATTERN_NEW: u8 = 65;
const TEMPO_COARSE: u8 = 66;
const VOLUME_WORD: u8 = 72;
const PAN_WORD: u8 = 73;
const STEP_DOT: u8 = 91;
const TEMPO_FINE: u8 = 93;
const LAYER_CHILD: u8 = 94;
const SLOT_INDEX: u8 = 98;
const ARRANGEMENT_NEW: u8 = 99;
const PLUGIN_COLOR: u8 = 128;
const ROOT_NOTE: u8 = 135;
const INSERT_OUTPUT: u8 = 147;
const INSERT_COLOR: u8 = 149;
const PATTERN_COLOR: u8 = 150;
const TEMPO: u8 = 156;
const OLD_NAME: u8 = 192;
const PATTERN_NAME: u8 = 193;
const TITLE: u8 = 194;
const COMMENTS: u8 = 195;
const SAMPLE_PATH: u8 = 196;
const VERSION: u8 = 199;
const INTERNAL_NAME: u8 = 201;
const PLUGIN_NAME: u8 = 203;
const INSERT_NAME: u8 = 204;
const GENRE: u8 = 206;
const ARTISTS: u8 = 207;
const WRAPPER: u8 = 212;
const PLUGIN_DATA: u8 = 213;
const LEVELS: u8 = 219;
const CONTROLS: u8 = 223;
const NOTES: u8 = 224;
const MIXER_PARAMS: u8 = 225;
const LINK: u8 = 227;
const ITEMS: u8 = 233;
const AUTOMATION: u8 = 234;
const ROUTING: u8 = 235;
const TIMESTAMP: u8 = 237;
const TRACK_DATA: u8 = 238;
const TRACK_NAME: u8 = 239;
const ARRANGEMENT_NAME: u8 = 241;

const TYPE_SAMPLER: u8 = 0;
const TYPE_GENERATOR: u8 = 2;
const TYPE_LAYER: u8 = 3;
const TYPE_AUDIO: u8 = 4;
const TYPE_AUTOMATION: u8 = 5;

/// What newer files add to a pattern's number in playlist items.
const PATTERN_BASE: u16 = 20_480;
/// Reversed row of the first playlist track, in files of FL 20.
const FIRST_ROW: u16 = 499;
/// Row of an FL 9 pattern block, less the pattern's number.
const BLOCK_ROW: u16 = 999;
const MUTED: u16 = 0x2000;
/// First mixer place of FL 12 and newer, and of older versions.
const PLACE: u16 = 0x7000;
const OLD_PLACE: u16 = 0x2000;
const PLACES: u16 = 64;
const TEMPO_TARGET: u32 = 0x4000_0005;

const SLOT_ON: u8 = 0;
const SLOT_MIX: u8 = 1;
const ROUTE: u8 = 64;
const VOLUME: u8 = 192;
const PAN: u8 = 193;

/// Every generator and effect that has a stand-in, two that have none, and one in another case.
const GENERATORS: [&str; 23] = [
    "3x Osc",
    "Sytrus",
    "Toxic Biohazard",
    "Fruity Kick",
    "Kick",
    "BooBass",
    "Fruity 808",
    "TS404",
    "Fruity Slicer",
    "Slicex",
    "FPC",
    "Fruity DrumSynth Live",
    "Fruity Granulizer",
    "SimSynth",
    "SimSynth Live",
    "WASP",
    "WASP XT",
    "PoiZone",
    "Harmless",
    "Fruity Soundfont Player",
    "sytrus",
    "Harmor",
    "Ogun",
];
const EFFECTS: [&str; 36] = [
    "Fruity Reverb",
    "Fruity Reverb 2",
    "Fruity Reeverb",
    "Fruity Reeverb 2",
    "Fruity Convolver",
    "Fruity Delay",
    "Fruity Delay 2",
    "Fruity Delay 3",
    "Fruity Delay Bank",
    "Fruity Parametric EQ",
    "Fruity Parametric EQ 2",
    "Fruity 7 Band EQualizer",
    "Fruity Limiter",
    "Fruity Compressor",
    "Fruity Multiband Compressor",
    "Maximus",
    "Soundgoodizer",
    "Fruity Chorus",
    "Fruity Flanger",
    "Fruity Flangus",
    "Fruity Phaser",
    "Fruity Filter",
    "Fruity Love Philter",
    "Fruity Fast Dist",
    "Fruity Blood Overdrive",
    "Fruity Squeeze",
    "Fruity WaveShaper",
    "Fruity Soft Clipper",
    "Fruity Stereo Enhancer",
    "Fruity Stereo Shaper",
    "Fruity Vocoder",
    "Vocodex",
    "Pitcher",
    "Fruity Spectroman",
    "Fruity Notebook",
    "FRUITY LIMITER",
];

/// Builds FL Studio project bytes event by event.
#[derive(Default)]
struct Writer {
    events: Vec<u8>,
    unicode: bool,
}

impl Writer {
    fn fl9() -> Self {
        let mut writer = Self::default();
        writer.text(VERSION, "9.0.0");
        writer
    }

    fn fl20() -> Self {
        let mut writer = Self::default();
        writer.text(VERSION, "20.8.4.2576");
        writer.unicode = true;
        writer
    }

    fn byte(&mut self, id: u8, value: u8) -> &mut Self {
        self.events.extend([id, value]);
        self
    }

    fn word(&mut self, id: u8, value: u16) -> &mut Self {
        self.events.push(id);
        self.events.extend(value.to_le_bytes());
        self
    }

    fn dword(&mut self, id: u8, value: u32) -> &mut Self {
        self.events.push(id);
        self.events.extend(value.to_le_bytes());
        self
    }

    fn data(&mut self, id: u8, payload: &[u8]) -> &mut Self {
        self.events.push(id);
        let mut length = payload.len();
        while length > 0x7f {
            self.events.push((length & 0x7f) as u8 | 0x80);
            length >>= 7;
        }
        self.events.push(length as u8);
        self.events.extend(payload);
        self
    }

    /// Text as the version of the file stores it, with its NUL.
    fn text(&mut self, id: u8, text: &str) -> &mut Self {
        let bytes: Vec<u8> = if self.unicode {
            text.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect()
        } else {
            // Latin-1, which these files store.
            text.chars()
                .map(|letter| u8::try_from(letter).unwrap_or(b'?'))
                .chain([0])
                .collect()
        };
        self.data(id, &bytes)
    }

    fn channel(&mut self, number: u16, kind: u8) -> &mut Self {
        self.word(CHANNEL_NEW, number).byte(CHANNEL_TYPE, kind)
    }

    fn generator(&mut self, number: u16, name: &str) -> &mut Self {
        self.channel(number, TYPE_GENERATOR)
            .text(INTERNAL_NAME, name)
    }

    fn sampler(&mut self, number: u16, name: &str, path: &str) -> &mut Self {
        self.channel(number, TYPE_SAMPLER)
            .text(SAMPLE_PATH, path)
            .text(OLD_NAME, name)
    }

    fn clip(&mut self, number: u16, name: &str, points: &[(f64, f64, u8)]) -> &mut Self {
        self.channel(number, TYPE_AUTOMATION)
            .text(PLUGIN_NAME, name)
            .data(AUTOMATION, &automation(points))
    }

    fn slot(&mut self, index: u16, name: &str, state: &[i32]) -> &mut Self {
        self.word(SLOT_INDEX, index)
            .text(INTERNAL_NAME, name)
            .data(PLUGIN_DATA, &fields(state))
    }

    fn link(&mut self, clip: u16, target: u32) -> &mut Self {
        let mut bytes = vec![0; 20];
        bytes[2..4].copy_from_slice(&clip.to_le_bytes());
        bytes[8..12].copy_from_slice(&target.to_le_bytes());
        self.data(LINK, &bytes)
    }

    fn finish(&self, ppq: u16) -> Vec<u8> {
        let mut file = b"FLhd".to_vec();
        file.extend(6u32.to_le_bytes());
        file.extend([0; 4]);
        file.extend(ppq.to_le_bytes());
        file.extend(b"FLdt");
        file.extend((self.events.len() as u32).to_le_bytes());
        file.extend(&self.events);
        file
    }
}

/// One 24-byte note.
fn note(position: u32, channel: u16, length: u32, key: u16, levels: [u8; 8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24);
    bytes.extend(position.to_le_bytes());
    bytes.extend(0x4000u16.to_le_bytes());
    bytes.extend(channel.to_le_bytes());
    bytes.extend(length.to_le_bytes());
    bytes.extend(key.to_le_bytes());
    bytes.extend(0u16.to_le_bytes());
    bytes.extend(levels);
    bytes
}

/// Fine pitch, a gap, release, color, pan, velocity, and modulation X and Y.
fn levels(velocity: u8, pan: u8) -> [u8; 8] {
    [120, 0, 64, 0, pan, velocity, 128, 128]
}

/// One playlist item.
struct Item {
    position: u32,
    /// The base and the index: a pattern when the index is higher, else a channel.
    plays: (u16, u16),
    length: u32,
    row: u16,
    flags: u16,
    offset: u32,
}

impl Item {
    fn new(position: u32, plays: (u16, u16), length: u32, row: u16) -> Self {
        Self {
            position,
            plays,
            length,
            row,
            flags: 0,
            offset: (-1.0f32).to_bits(),
        }
    }

    fn pattern(position: u32, number: u16, length: u32, track: u16) -> Self {
        Self::new(
            position,
            (PATTERN_BASE, PATTERN_BASE + number),
            length,
            FIRST_ROW - track,
        )
    }

    fn channel(position: u32, number: u16, length: u32, track: u16) -> Self {
        Self::new(position, (PATTERN_BASE, number), length, FIRST_ROW - track)
    }

    /// A pattern block of FL 9.
    fn block(position: u32, number: u16, length: u32) -> Self {
        Self::new(position, (0, 0x6000), length, BLOCK_ROW - number)
    }

    fn from(mut self, offset: u32) -> Self {
        self.offset = offset;
        self
    }

    fn muted(mut self) -> Self {
        self.flags = MUTED;
        self
    }

    fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(32);
        bytes.extend(self.position.to_le_bytes());
        bytes.extend(self.plays.0.to_le_bytes());
        bytes.extend(self.plays.1.to_le_bytes());
        bytes.extend(self.length.to_le_bytes());
        bytes.extend(self.row.to_le_bytes());
        bytes.extend([0, 0, 120, 0]);
        bytes.extend(self.flags.to_le_bytes());
        bytes.extend([64, 100, 128, 128]);
        bytes.extend(self.offset.to_le_bytes());
        bytes.extend((-1.0f32).to_le_bytes());
        bytes
    }
}

fn items(items: &[Item]) -> Vec<u8> {
    items.iter().flat_map(Item::bytes).collect()
}

/// Items of FL 21 and newer, which have 60 bytes.
fn wide_items(items: &[Item]) -> Vec<u8> {
    items
        .iter()
        .flat_map(|item| [item.bytes(), vec![0; 28]].concat())
        .collect()
}

/// Channel levels: pan then volume.
fn channel_levels(pan: i32, volume: u32) -> Vec<u8> {
    let mut bytes = pan.to_le_bytes().to_vec();
    bytes.extend(volume.to_le_bytes());
    bytes.extend([0; 16]);
    bytes
}

/// A mixer parameter at a place word.
fn param(id: u8, place: u16, value: i32) -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0, id, 0];
    bytes.extend(place.to_le_bytes());
    bytes.extend(value.to_le_bytes());
    bytes
}

/// Little-endian 32-bit fields, as FL saves plugin states.
fn fields(values: &[i32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// An automation clip's data: points of (beats since the last, value, mode).
fn automation(points: &[(f64, f64, u8)]) -> Vec<u8> {
    let mut bytes = vec![0; 17];
    bytes.extend((points.len() as u32).to_le_bytes());
    for (delta, value, mode) in points {
        bytes.extend(delta.to_le_bytes());
        bytes.extend(value.to_le_bytes());
        bytes.extend((f32::from(*mode) / 16.0 - 0.5).to_le_bytes());
        bytes.extend([*mode, 0, 0, 0]);
    }
    bytes.extend([0; 8]);
    bytes
}

/// Pattern control points of (position, setting, channel, value).
fn controls(points: &[(u32, u16, u16, i32)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (position, setting, channel, value) in points {
        bytes.extend(position.to_le_bytes());
        bytes.extend(setting.to_le_bytes());
        bytes.extend(channel.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// The target word of plugin parameter `index` in a mixer slot.
fn slot_param(insert: u16, slot: u16, index: u16) -> u32 {
    (u32::from(PLACE + insert * PLACES + slot) << 16) | u32::from(0x8000 | index)
}

/// The target word of a mixer setting.
fn mixer_setting(insert: u16, id: u8) -> u32 {
    (u32::from(PLACE + insert * PLACES) << 16) | 0x1f00 | u32::from(id)
}

/// A mono 16-bit WAV of silent frames, for the songs that play one.
pub fn wav(rate: u32, frames: u32) -> Vec<u8> {
    let data = frames * 2;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * 2).to_le_bytes());
    bytes.extend([2, 0, 16, 0]);
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    bytes.resize(bytes.len() + data as usize, 0);
    bytes
}

/// Every song: its name and the file.
pub fn all() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("fl9", fl9()),
        ("fl20", fl20()),
        ("settings", settings()),
        ("osc", osc()),
        ("soundgoodizer", soundgoodizer()),
        ("generators", generators()),
        ("effects", effects()),
        ("samples", samples()),
        ("soundfonts", soundfonts()),
        ("envelopes", envelopes()),
        ("curves", curves()),
        ("plugin-automation", plugin_automation()),
        ("slot-automation", slot_automation()),
        ("controls", pattern_controls()),
        ("fine-pitch", fine_pitch()),
        ("offsets", offsets()),
        ("wide-items", wide()),
        ("high-inserts", high_inserts()),
        ("full-mixer", full_mixer()),
        ("arrangements", arrangements()),
        ("layers", layers()),
        ("crowded", crowded()),
        ("ppq-192", other_ppq(192)),
        ("ppq-0", other_ppq(0)),
        ("empty", Writer::fl20().finish(96)),
        ("no-version", Writer::default().finish(96)),
    ]
}

/// Two channels, a note pattern, a step pattern, pattern blocks and a mixer with effects.
fn fl9() -> Vec<u8> {
    let mut w = Writer::fl9();
    w.word(TEMPO_COARSE, 140)
        .word(TEMPO_FINE, 500)
        .byte(NUMERATOR, 3)
        .byte(BEAT, 4)
        .text(TITLE, "Night")
        .text(GENRE, "Jerk")
        .text(ARTISTS, "Someoné")
        .text(COMMENTS, "Two lines\r\nof \"text\"")
        .data(
            TIMESTAMP,
            &[45_123.625f64.to_le_bytes(), 0.5f64.to_le_bytes()].concat(),
        );
    let mut notes = note(96, 1, 48, 64, levels(128, 0));
    notes.extend(note(0, 1, 24, 200, levels(64, 64)));
    w.word(PATTERN_NEW, 1).data(NOTES, &notes);
    w.channel(0, TYPE_SAMPLER)
        .byte(CHANNEL_ENABLED, 1)
        .byte(ROUTED_TO, 2)
        .data(LEVELS, &channel_levels(12_800, 5_000))
        .text(
            SAMPLE_PATH,
            "%FLStudioFactoryData%\\Data\\Patches\\Kick.wav",
        )
        .text(OLD_NAME, "Kick")
        .dword(PLUGIN_COLOR, 0x0000_00ff)
        .dword(ROOT_NOTE, 48)
        .word(PATTERN_NEW, 2)
        .word(STEP_DOT, 256)
        .word(STEP_DOT, 260)
        .word(STEP_DOT, 260)
        .text(PATTERN_NAME, "Drums")
        .dword(PATTERN_COLOR, 0x0012_3456);
    w.generator(1, "3x Osc")
        .byte(CHANNEL_ENABLED, 0)
        .word(VOLUME_WORD, 7_777)
        .word(PAN_WORD, 1_234)
        .text(OLD_NAME, "Lead");
    w.generator(2, "Harmor").text(OLD_NAME, "Pad");
    w.data(
        ITEMS,
        &items(&[
            Item::block(0, 1, 384),
            Item::block(384, 2, 384).muted(),
            Item::block(9, 7, 1),
        ]),
    );
    w.dword(INSERT_COLOR, 0x0010_2030)
        .text(INTERNAL_NAME, "Fruity Reeverb")
        .data(WRAPPER, &fields(&[0, 0]))
        .text(INTERNAL_NAME, "Fruity Notebook")
        .data(WRAPPER, &fields(&[0, 1]))
        .dword(INSERT_OUTPUT, 0);
    w.text(INSERT_NAME, "Drums bus")
        .data(ROUTING, &[1, 0, 0, 0])
        .dword(INSERT_OUTPUT, u32::MAX);
    w.text(INSERT_NAME, "Kick")
        .text(INTERNAL_NAME, "Fruity Limiter")
        .data(WRAPPER, &fields(&[2, 0]))
        .data(ROUTING, &[1, 1, 0, 0])
        .dword(INSERT_OUTPUT, u32::MAX);
    let place = |insert: u16, slot: u16| OLD_PLACE + insert * PLACES + slot;
    let params = [
        param(VOLUME, place(2, 0), 6_400),
        param(PAN, place(2, 0), -3_200),
        param(SLOT_MIX, place(0, 0), 6_400),
        param(SLOT_ON, place(0, 1), 0),
        param(ROUTE + 1, place(2, 0), 3_200),
    ];
    w.data(MIXER_PARAMS, &params.concat());
    w.finish(96)
}

/// Named tracks, an audio clip and text in UTF-16.
fn fl20() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.dword(TEMPO, 92_500)
        .word(PATTERN_NEW, 1)
        .text(PATTERN_NAME, "Hook ♪ 🎹")
        .data(NOTES, &note(0, 0, 96, 60, levels(100, 64)));
    w.generator(0, "Sytrus").text(PLUGIN_NAME, "Keys");
    w.channel(1, TYPE_AUDIO)
        .text(SAMPLE_PATH, "C:\\Users\\me\\Vox.wav")
        .text(PLUGIN_NAME, "Vox");
    w.channel(2, TYPE_AUDIO)
        .text(SAMPLE_PATH, "Vox.wav")
        .text(PLUGIN_NAME, "\u{a0}Vox again\u{2003}");
    w.data(
        ITEMS,
        &items(&[
            Item::pattern(0, 1, 384, 0),
            Item::channel(768, 1, 192, 2),
            Item::channel(768, 2, 0, 1),
            Item::channel(5, 9, 192, 3),
        ]),
    )
    .data(TRACK_DATA, &[0; 4])
    .text(TRACK_NAME, "Melody")
    .data(TRACK_DATA, &[0; 4])
    .data(TRACK_DATA, &[0; 4])
    .text(TRACK_NAME, "Vocals");
    w.finish(96)
}

fn eq_state() -> Vec<i32> {
    let mut eq = vec![8, 600, 0, -300, 0, 0, 0, 0];
    eq.extend([37_114, 10_000, 20_000, 30_000, 40_000, 50_000, 60_000]);
    eq.extend([32_768, 1_000, 0, 65_536, 20_000, 9, 12_345]);
    eq.extend([5, 6, 6, 0, 4, 2, 7]);
    eq.extend([2; 7]);
    eq.push(-250);
    eq
}

const REVERB_STATE: [i32; 16] = [
    10_001, 75, 40, 48, 50, 100, 30, 221, 100, 500, 32, 128, 64, 128, 684, 1_024,
];
const DELAY_STATE: [i32; 27] = [
    1, 6_000, 2, 1, 0, 96, 3_000, 500, 6_000, 3_000, 0, 0, 0, 3_000, 0, 3_000, 0, 3_000, 3_000, 0,
    0, 0, 60_000, 6_000, 6_000, 0, 6_000,
];
const LIMITER_STATE: [i32; 19] = [
    7, 1_000, 1_000, 500, 1_115, 3, 5_000, 3, 2_882, 1_000, 0, 0, 0, 6_666, 1, 650, 1_000, 0, 4_187,
];

/// Effects whose settings carry over, and one whose state is broken.
fn settings() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.dword(TEMPO, 120_000);
    let eq = eq_state();
    w.slot(0, "Fruity Parametric EQ 2", &eq);
    let mut reverb = fields(&REVERB_STATE);
    reverb.extend([0, 0]);
    w.word(SLOT_INDEX, 1)
        .text(INTERNAL_NAME, "Fruity Reeverb 2")
        .data(PLUGIN_DATA, &reverb);
    w.slot(2, "Fruity Delay 3", &DELAY_STATE)
        .slot(3, "Fruity Limiter", &LIMITER_STATE)
        .slot(4, "Fruity Soft Clipper", &[64, 128])
        .slot(5, "Fruity Fast Dist", &[128, 5, 1, 64, 128])
        .slot(6, "Fruity Compressor", &[1, 2, 3]);
    let mut broken = eq.clone();
    broken[22] = 9;
    w.slot(7, "Fruity Parametric EQ 2", &broken)
        .slot(8, "Fruity Parametric EQ", &eq[1..29])
        .dword(INSERT_OUTPUT, u32::MAX);
    // The same with other values: tempo-free delay, tempo-synced predelay, silent levels.
    let mut delay = DELAY_STATE;
    delay[3] = 0;
    delay[5] = 333;
    delay[24] = 0;
    delay[26] = 0;
    let mut reverb = fields(&REVERB_STATE);
    reverb.extend([1, 0]);
    w.slot(0, "Fruity Delay 3", &delay)
        .word(SLOT_INDEX, 1)
        .text(INTERNAL_NAME, "Fruity Reeverb 2")
        .data(PLUGIN_DATA, &reverb);
    let mut limiter = LIMITER_STATE;
    limiter[1] = 0;
    limiter[3] = 1_000;
    limiter[4] = 9_999;
    limiter[6] = 1;
    w.slot(2, "Fruity Limiter", &limiter)
        .slot(3, "Fruity Soft Clipper", &[0, 0])
        .slot(4, "Fruity Fast Dist", &[0, 0, 0, 0, 0])
        .slot(5, "Fruity Limiter", &[7, 1])
        .slot(6, "Soundgoodizer", &[3, 4, 1])
        .dword(INSERT_OUTPUT, u32::MAX);
    w.finish(96)
}

fn osc() -> Vec<u8> {
    let state = [
        14, 0, 3, 0, 0, 0, 0, 64, -64, 1, -12, 25, 0, 0, 0, 0, 5, 12, -10, 0, 0, 0, 0,
    ];
    let mut w = Writer::fl9();
    w.generator(0, "3x Osc").data(PLUGIN_DATA, &fields(&state));
    w.finish(96)
}

fn soundgoodizer() -> Vec<u8> {
    let mut w = Writer::fl9();
    w.dword(INSERT_COLOR, 0)
        .text(INTERNAL_NAME, "Soundgoodizer")
        .data(PLUGIN_DATA, &fields(&[3, 2, 750]))
        .dword(INSERT_OUTPUT, 0);
    w.finish(96)
}

/// Every generator by its name, then behind the wrapper that FL puts around hosted plugins.
fn generators() -> Vec<u8> {
    let mut w = Writer::fl20();
    for (number, name) in (0..).zip(GENERATORS) {
        w.generator(number, name)
            .data(PLUGIN_DATA, &fields(&[1, 2, 3]));
    }
    for (number, name) in (100..).zip(["Serum", "Sytrus", "FPC"]) {
        w.generator(number, "Fruity Wrapper")
            .text(PLUGIN_NAME, name)
            .data(PLUGIN_DATA, &[0; 40]);
    }
    w.generator(200, "Fruity Wrapper");
    w.finish(96)
}

/// Every effect over several inserts, by its name and behind the wrapper.
fn effects() -> Vec<u8> {
    let mut w = Writer::fl20();
    for names in EFFECTS.chunks(8) {
        for (slot, name) in (0..).zip(names) {
            // From the last slot to the first, to see the order put right.
            w.slot(9 - slot, name, &[]);
        }
        w.dword(INSERT_OUTPUT, u32::MAX);
    }
    for slot in 0..12 {
        w.word(SLOT_INDEX, slot)
            .text(INTERNAL_NAME, "Fruity Wrapper")
            .text(
                PLUGIN_NAME,
                ["Pro-Q 3", "Fruity Delay", "OTT"][usize::from(slot % 3)],
            );
    }
    w.word(SLOT_INDEX, 12)
        .text(INTERNAL_NAME, "Unknown")
        .text(PLUGIN_NAME, "Fruity Chorus");
    w.dword(INSERT_OUTPUT, u32::MAX);
    w.finish(96)
}

/// Samples of every kind: beside the file, factory ones with and without a stand-in, missing ones,
/// the same file twice, and paths that lead nowhere.
fn samples() -> Vec<u8> {
    let mut w = Writer::fl9();
    let paths = [
        "C:\\Samples\\Mine\\Thing.wav",
        "D:\\Elsewhere\\Vox.wav",
        "Vox.wav",
        "folder/./Vox.wav",
        "\\Patches\\Packs\\Drums\\Kicks\\Big_Kick_2.wav",
        "%FLStudioFactoryData%\\Data\\Patches\\Packs\\Hats\\Open_Hat.wav",
        "\\Patches\\Packs\\Legacy\\Clap_1.wav",
        "\\Patches\\Packs\\Vocals\\Shout.wav",
        "%FLStudioUserData%\\Mine\\Snare.wav",
        "C:\\",
        "..",
        "../in/Vox.wav",
        "/tmp//no/such/./file.wav",
        "/tmp/no/such/file.wav",
        "no extension",
        "808 bd é.wav",
        "\\Patches\\808 bd é.wav",
        ".",
        "trailing\\",
    ];
    for (number, path) in (0..).zip(paths) {
        w.sampler(number, &format!("Drum {number}"), path);
    }
    // A channel without a name takes the sample's.
    w.channel(50, TYPE_SAMPLER)
        .text(SAMPLE_PATH, "C:\\Deep\\Folder\\Hit.one.wav");
    w.finish(96)
}

fn soundfonts() -> Vec<u8> {
    let state = |path: &str| {
        let mut state = fields(&[2, 1, 0, 128, 128, 0]);
        state.extend([0xff; 32]);
        state.push(path.len() as u8);
        state.extend(path.bytes());
        state.extend([0xff; 8]);
        state
    };
    let mut w = Writer::fl9();
    let paths = [
        "C:\\Fonts\\Warm Strings.sf2",
        "\\Patches\\Soundfonts\\STR_Ensemble.sf2",
        "Grand Piano.SF2",
        "Nothing known.sf2",
        ".sf2",
    ];
    for (number, path) in (0..).zip(paths) {
        w.generator(number, "Fruity soundfont player")
            .data(PLUGIN_DATA, &state(path))
            .text(OLD_NAME, "Strings");
    }
    w.generator(20, "Fruity Soundfont Player");
    w.finish(96)
}

/// Automation clips for a channel, the mixer, the tempo and a plugin.
fn envelopes() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.link(1, 0)
        .link(2, mixer_setting(1, VOLUME))
        .link(3, TEMPO_TARGET)
        .link(4, 0x8000)
        .link(5, 1)
        .link(6, 4)
        .link(6, 9)
        .link(7, 0x2000_0000 | 0x1f00)
        .link(7, 0x5000_0000);
    w.channel(0, TYPE_SAMPLER).text(PLUGIN_NAME, "Kick");
    w.clip(1, "Fade", &[(0.0, 0.0, 0), (2.0, 0.781_25, 2)])
        .clip(2, "Bus", &[(0.0, 0.8, 0), (0.3, 0.33, 10)])
        .clip(3, "Speed", &[(0.0, 0.214_843_75, 0), (7.7, 1.5, 3)])
        .clip(4, "Knob", &[(0.0, 0.5, 0)])
        .clip(5, "Pan", &[(0.0, 0.1, 0), (0.1, 0.9, 5)])
        .clip(6, "Pitch", &[(0.0, 0.51, 0), (1.0, 0.0, 8)])
        .clip(7, "Slot switch", &[(0.0, 0.5, 0)])
        .clip(8, "Loose", &[]);
    w.channel(9, TYPE_AUTOMATION)
        .text(PLUGIN_NAME, "Broken")
        .data(AUTOMATION, &automation(&[(0.0, 0.5, 0)])[..40]);
    w.data(
        ITEMS,
        &items(&[
            Item::channel(0, 1, 384, 0).from(1.0f32.to_bits()),
            Item::channel(0, 4, 384, 1),
            Item::channel(96, 3, 384, 2).from(f32::NAN.to_bits()),
        ]),
    );
    w.dword(INSERT_OUTPUT, u32::MAX)
        .dword(INSERT_OUTPUT, u32::MAX);
    w.finish(96)
}

/// Every point mode, with tensions and values out of range.
fn curves() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.link(1, 0);
    w.generator(0, "FPC");
    let mut points: Vec<(f64, f64, u8)> = (0..=20)
        .map(|mode| (0.37, f64::from(mode) / 20.0, mode))
        .collect();
    points.extend([
        (-3.0, 2.0, 0),
        (f64::NAN, f64::INFINITY, 255),
        (1e300, -1.0, 1),
    ]);
    w.clip(1, "Shapes", &points);
    w.finish(480)
}

/// Clips that drive plugin parameters and mixer settings, some of which cannot be automated.
fn plugin_automation() -> Vec<u8> {
    let mut w = Writer::fl20();
    for (clip, target) in [
        (1, slot_param(0, 0, 1)),
        (2, slot_param(0, 1, 3)),
        (3, slot_param(0, 2, 2)),
        (4, slot_param(0, 3, 0)),
        (5, mixer_setting(1, ROUTE)),
        (6, mixer_setting(1, SLOT_MIX)),
        (7, slot_param(0, 9, 0)),
        (8, 0x8004),
        (9, mixer_setting(1, PAN)),
        (9, mixer_setting(1, ROUTE)),
        (10, slot_param(0, 0, 0)),
        (11, slot_param(0, 1, 2)),
        (12, slot_param(0, 1, 4)),
        (12, slot_param(0, 1, 3)),
        (13, 0x0063_8000),
    ] {
        w.link(clip, target);
    }
    w.generator(0, "3x Osc");
    let names = [
        "Clip out",
        "Dist mix",
        "Squash",
        "Serum",
        "Send",
        "Slot mix",
        "Empty",
        "Osc",
        "Pan",
        "Clip in",
        "Dist shape",
        "Dist out",
        "Nobody",
    ];
    for (number, name) in (1..).zip(names) {
        w.clip(number, name, &[(0.0, 0.8, 0), (1.0, 0.5, 2), (1.0, 0.0, 0)]);
    }
    w.slot(0, "Fruity Soft Clipper", &[100, 128])
        .slot(1, "Fruity Fast Dist", &[128, 10, 0, 128, 128])
        .slot(2, "Fruity Compressor", &[1, 2, 3])
        .word(SLOT_INDEX, 3)
        .text(INTERNAL_NAME, "Fruity Wrapper")
        .text(PLUGIN_NAME, "Serum")
        .dword(INSERT_OUTPUT, u32::MAX)
        .dword(INSERT_OUTPUT, u32::MAX);
    w.finish(96)
}

/// Clips that drive a send, and an effect's switch and mix.
fn slot_automation() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.link(1, mixer_setting(2, ROUTE + 1))
        .link(2, mixer_setting(0, SLOT_ON))
        .link(3, mixer_setting(0, SLOT_MIX));
    w.generator(0, "3x Osc");
    for (number, name) in (1..).zip(["Send", "Reverb on", "Reverb mix"]) {
        w.clip(number, name, &[(0.0, 0.8, 0), (1.0, 0.25, 2)]);
    }
    w.word(SLOT_INDEX, 0)
        .text(INTERNAL_NAME, "Fruity Reeverb")
        .dword(INSERT_OUTPUT, 0)
        .text(INSERT_NAME, "Bus")
        .data(ROUTING, &[1, 0, 0, 0])
        .dword(INSERT_OUTPUT, u32::MAX)
        .text(INSERT_NAME, "Lead")
        .data(ROUTING, &[1, 1, 0, 0])
        .dword(INSERT_OUTPUT, u32::MAX);
    w.finish(96)
}

fn pattern_controls() -> Vec<u8> {
    let mut w = Writer::fl9();
    w.channel(0, TYPE_SAMPLER).text(OLD_NAME, "Kick");
    w.channel(3, TYPE_SAMPLER).text(OLD_NAME, "Snare");
    w.word(PATTERN_NEW, 1)
        .data(NOTES, &note(0, 0, 24, 60, levels(100, 64)))
        .data(
            CONTROLS,
            &controls(&[
                (0, 0, 0, 5_000),
                (96, 0, 0, 10_000),
                (48, 1, 0, 12_800),
                (0, 99, 0, 1),
                (96, 4, 3, -250),
                (12, 4, 3, 9_999),
                (12, 4, 3, 100),
                (0, 0, 7, 1),
            ]),
        );
    w.data(
        ITEMS,
        &items(&[Item::block(0, 1, 384), Item::block(768, 1, 384)]),
    );
    w.finish(96)
}

/// Detuned notes on a sampler, a stand-in, a placeholder and an audio clip, and every other setting.
fn fine_pitch() -> Vec<u8> {
    let mut w = Writer::fl9();
    w.channel(0, TYPE_SAMPLER);
    w.generator(1, "3x Osc").generator(2, "Harmor");
    let mut notes = Vec::new();
    for channel in 0..4 {
        for step in 0..32u8 {
            let value = step.wrapping_mul(37);
            let settings = [
                value,
                0,
                value.wrapping_add(9),
                step,
                value.wrapping_mul(3),
                255 - value,
                value.wrapping_add(100),
                value.wrapping_mul(5),
            ];
            let mut one = note(u32::from(value), channel, u32::from(step), 60, settings);
            // Slides, and groups.
            one[4] = step % 16;
            one[14] = step % 3;
            notes.extend(one);
        }
    }
    w.word(PATTERN_NEW, 1).data(NOTES, &notes);
    w.finish(96)
}

/// Clips that start inside a pattern, a sample that can be read and one that is missing.
fn offsets() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.word(PATTERN_NEW, 1)
        .data(NOTES, &note(0, 0, 96, 60, levels(100, 64)));
    w.channel(0, TYPE_AUDIO).text(SAMPLE_PATH, "Vox.wav");
    w.channel(1, TYPE_AUDIO).text(SAMPLE_PATH, "Gone.wav");
    w.data(
        ITEMS,
        &items(&[
            Item::pattern(0, 1, 384, 0).from(48),
            Item::pattern(0, 1, 384, 0).from(u32::MAX),
            Item::channel(0, 0, 384, 1).from(500.0f32.to_bits()),
            Item::channel(0, 1, 384, 2).from(500.0f32.to_bits()),
            Item::channel(0, 1, 384, 2).from(f32::MAX.to_bits()),
        ]),
    );
    w.finish(96)
}

fn wide() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.word(PATTERN_NEW, 1)
        .data(NOTES, &note(0, 0, 96, 60, levels(100, 64)));
    w.channel(0, TYPE_SAMPLER);
    let list: Vec<Item> = (0..9)
        .map(|at| Item::pattern(at * 96, 1, 96, at as u16 * 3))
        .collect();
    w.data(ITEMS, &wide_items(&list));
    w.finish(96)
}

/// An insert that Melorrhagia has no number for moves to a free track.
fn high_inserts() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.channel(0, TYPE_SAMPLER).byte(ROUTED_TO, 40);
    let mut to_master = vec![0u8; 41];
    to_master[0] = 1;
    for index in 0..=40 {
        if index == 40 {
            w.text(INSERT_NAME, "Vox bus");
        }
        w.data(ROUTING, &to_master).dword(INSERT_OUTPUT, u32::MAX);
    }
    w.data(MIXER_PARAMS, &param(VOLUME, PLACE + 40 * PLACES, 6_400));
    w.finish(96)
}

/// More named inserts than there is room for, all routed to each other.
fn full_mixer() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.channel(0, TYPE_SAMPLER).byte(ROUTED_TO, 60);
    w.channel(1, TYPE_SAMPLER).byte(ROUTED_TO, 255);
    w.channel(2, TYPE_SAMPLER).byte(ROUTED_TO, 100);
    let mut params = Vec::new();
    for index in 0..70u16 {
        if index % 5 != 4 {
            w.text(INSERT_NAME, &format!("Bus {index}"));
        }
        w.data(ROUTING, &[1; 70])
            .dword(INSERT_COLOR, u32::from(index) * 0x0003_0201)
            .dword(INSERT_OUTPUT, u32::MAX);
        let place = PLACE + index * PLACES;
        params.extend(param(VOLUME, place, i32::from(index) * 300 - 500));
        params.extend(param(PAN, place, i32::from(index) * 200 - 7_000));
        params.extend(param(
            ROUTE + (index % 40) as u8,
            place,
            i32::from(index) * 500,
        ));
        params.extend(param(ROUTE - 1, place, 9));
    }
    w.data(MIXER_PARAMS, &params);
    w.finish(96)
}

fn arrangements() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.word(PATTERN_NEW, 1)
        .data(NOTES, &note(0, 0, 96, 60, levels(100, 64)));
    w.channel(0, TYPE_SAMPLER);
    for (number, name, track) in [
        (0, "Main", "Lead"),
        (1, "Radio edit", "Other"),
        (2, "", "Third"),
    ] {
        w.word(ARRANGEMENT_NEW, number)
            .text(ARRANGEMENT_NAME, name)
            .data(
                ITEMS,
                &items(&[Item::pattern(u32::from(number) * 960, 1, 384, number)]),
            )
            .data(TRACK_DATA, &[0; 4])
            .text(TRACK_NAME, track);
    }
    w.finish(96)
}

/// Layers with children that come later, are missing, or are themselves.
fn layers() -> Vec<u8> {
    let mut w = Writer::fl20();
    w.channel(0, TYPE_LAYER).text(PLUGIN_NAME, "Stack");
    for child in [1, 2, 0, 77, 3] {
        w.word(LAYER_CHILD, child);
    }
    w.generator(1, "Sytrus").generator(2, "BooBass");
    w.channel(3, TYPE_LAYER);
    for child in 0..60 {
        w.word(LAYER_CHILD, child);
    }
    // The number of the first layer again, which is left out.
    w.channel(0, TYPE_SAMPLER).text(PLUGIN_NAME, "Twin");
    w.word(PATTERN_NEW, 3)
        .data(NOTES, &note(0, 3, 96, 60, levels(100, 64)));
    w.finish(96)
}

/// More channels than Melorrhagia has.
fn crowded() -> Vec<u8> {
    let mut w = Writer::fl9();
    for number in 0..140 {
        w.channel(number, TYPE_SAMPLER);
    }
    w.word(PATTERN_NEW, 1);
    let notes: Vec<u8> = (0..140)
        .flat_map(|at| note(u32::from(at) * 7, at, 5, 40 + at, levels(90, 64)))
        .collect();
    w.data(NOTES, &notes);
    w.finish(96)
}

fn other_ppq(ppq: u16) -> Vec<u8> {
    let mut w = Writer::fl9();
    w.dword(TEMPO, 9_000);
    w.channel(0, TYPE_SAMPLER);
    let notes: Vec<u8> = (0..20)
        .flat_map(|at| note(at * 31, 0, at, 60, levels(100, 64)))
        .collect();
    w.word(PATTERN_NEW, 1).data(NOTES, &notes);
    w.finish(ppq)
}

/// Sizes of `large`: about 13 MB, as the biggest projects of long songs are.
const LARGE_CHANNELS: u16 = 120;
const LARGE_PATTERNS: u16 = 400;
const LARGE_NOTES: usize = 1_000;
const LARGE_ITEMS: usize = 20_000;
const LARGE_CONTROLS: usize = 200;
const LARGE_CLIPS: u16 = 40;
const LARGE_POINTS: usize = 2_000;

/// A project with 400,000 notes, for the speed comparison.
pub fn large() -> Vec<u8> {
    let mut random = Random::new(0x5eed_f00d);
    let mut w = Writer::fl20();
    for channel in 0..LARGE_CHANNELS {
        let name = GENERATORS[usize::from(channel) % GENERATORS.len()];
        w.generator(channel, name)
            .text(PLUGIN_NAME, &format!("Part {channel}"))
            .byte(ROUTED_TO, (channel % 32) as u8);
    }
    for clip in 0..LARGE_CLIPS {
        w.link(LARGE_CHANNELS + clip, u32::from(clip) << 16);
        let points: Vec<_> = (0..LARGE_POINTS)
            .map(|at| (0.25, random.below(1_000) as f64 / 1_000.0, (at % 4) as u8))
            .collect();
        // Channels past the limit are not imported, so the clips come after the last that is.
        w.clip(LARGE_CHANNELS + clip, &format!("Move {clip}"), &points);
    }
    for pattern in 1..=LARGE_PATTERNS {
        let notes: Vec<u8> = (0..LARGE_NOTES)
            .flat_map(|at| {
                let velocity = random.below(128) as u8;
                note(
                    at as u32 * 6,
                    random.below(usize::from(LARGE_CHANNELS)) as u16,
                    24,
                    24 + random.below(72) as u16,
                    levels(velocity, 64),
                )
            })
            .collect();
        let points: Vec<_> = (0..LARGE_CONTROLS)
            .map(|at| {
                (
                    at as u32 * 12,
                    (at % 2) as u16,
                    pattern % 100,
                    random.below(12_800) as i32,
                )
            })
            .collect();
        w.word(PATTERN_NEW, pattern)
            .text(PATTERN_NAME, &format!("Phrase {pattern}"))
            .data(NOTES, &notes)
            .data(CONTROLS, &controls(&points));
    }
    let list: Vec<Item> = (0..LARGE_ITEMS)
        .map(|at| {
            let pattern = 1 + random.below(usize::from(LARGE_PATTERNS)) as u16;
            Item::pattern(at as u32 * 48, pattern, 384, (at % 200) as u16)
        })
        .collect();
    w.data(ITEMS, &items(&list));
    for _ in 0..33 {
        w.slot(0, "Fruity Reeverb 2", &[])
            .dword(INSERT_OUTPUT, u32::MAX);
    }
    w.finish(96)
}
