import type { Extra } from "./extras.types";

const rows: readonly Extra[] = [
  {
    title: "Chance",
    text: "Give any note or step a chance to sound. Each repeat of the pattern rolls again, and an export plays exactly what you heard.",
  },
  {
    title: "Sounds that fit",
    text: "The browser shows the key and tempo of a sound when it is sure of them. One filter leaves only what fits your song.",
  },
  {
    title: "Wait for input",
    shortcut: "Cmd+I",
    text: "Recording starts with your first note. New notes join the pattern or replace what was there, and the pitch wheel is recorded too.",
  },
  {
    title: "Step editing",
    shortcut: "Cmd+E",
    text: "Write a melody one note or chord at a time from your keyboard, with the song stopped.",
  },
  {
    title: "Speaker check",
    text: "Hear your mix as a phone, a laptop, earbuds or a mono speaker would play it. Exports never have it.",
  },
  {
    title: "Reference track",
    shortcut: "Shift+F9",
    text: "Switch between your song and a finished one, played equally loud.",
  },
  {
    title: "History",
    shortcut: "Shift+F6",
    text: "Every undo step by name. Click one to go back to it.",
  },
  {
    title: "Notes",
    shortcut: "Shift+F7",
    text: "Lyrics, ideas and credits, saved in the project.",
  },
];

export const extras = {
  title: "Small things that finish songs.",
  intro: "Shortcuts are for macOS. On Windows and Linux, press Ctrl for Cmd.",
  rows,
};
