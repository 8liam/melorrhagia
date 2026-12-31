import type { FaqProps } from "./faq.types";

export const faq: FaqProps = {
  headline: "Before you install",
  questions: [
    {
      question: "What is Melorrhagia?",
      answer:
        "A digital audio workstation (DAW): a desktop app for making beats and songs from patterns. It runs on macOS, Windows and Linux.",
    },
    {
      question: "What is it written in?",
      answer:
        "Blood, a programming language: the interface, the audio engine, the built-in plugins and the MCP server. Below that, Blood's own interface library opens the window with some C and Objective-C. Everything you see is painted in blood as well.",
    },
    {
      question: "Is it free?",
      answer:
        "Yes. Melorrhagia is open source under the MIT license, and the included sample packs are CC0 1.0.",
    },
    {
      question: "Will it feel familiar?",
      answer:
        "If you have used a pattern-based DAW, the workflow should. You program patterns, then arrange them in a playlist.",
    },
    {
      question: "Which platform is the most tested?",
      answer:
        "macOS. Melorrhagia was built there, and testing so far is mostly automated. The Windows and Linux builds pass the same tests, but nobody has used their window yet.",
    },
    {
      question: "What can I export?",
      answer:
        "The finished song, a range or the pattern as stereo WAV (16, 24 or 32-bit float), FLAC (16 or 24-bit), MP3 or Ogg. It runs in the background with a progress bar.",
    },
    {
      question: "What happens if it crashes?",
      answer:
        "An edited project is backed up every 5 minutes, and the last 10 backups are kept. Your own file is never touched. After a crash, Melorrhagia offers to open the latest backup.",
    },
    {
      question: "Can I record into it?",
      answer:
        "Yes. Record notes from a MIDI controller or your computer keyboard into a pattern, or record audio input as a WAV take on the playlist. Pitch bend is recorded too, but only some instruments play it back so far.",
    },
  ],
};
