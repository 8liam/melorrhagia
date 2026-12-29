import type { Destination } from "./mcp-diagram.types";

/** Rows in the 1200x520 drawing. `veins` in scripts/blood/site-art.py uses them. */
const height = 520;
const toolRows = [
  { tool: "search_samples", y: 100, left: 13 },
  { tool: "chord_progression", y: 168, left: 8.5 },
  { tool: "write_drum_groove", y: 236, left: 4 },
  { tool: "arrange_sections", y: 304, left: 4 },
  { tool: "set_mixer_track", y: 372, left: 8.5 },
  { tool: "render_wav", y: 440, left: 13 },
];

export const diagram = {
  server: "melorrhagia-mcp",
  client: "Your AI client calls a tool",
  project: "The project changes",
  tools: toolRows.map(({ tool, y, left }) => ({
    tool,
    left: `${left}%`,
    top: `${(y / height) * 100}%`,
  })),
  veins: { widths: [1100, 1600, 2400], sizes: "(min-width: 1600px) 1420px, 89vw" },
};

export const destinations: Destination[] = [
  {
    title: "Live",
    text: "Edits show up in the running app at once, and you can undo them there.",
    platforms: "macOS and Linux",
  },
  {
    title: "Headless",
    text: "With the app closed, it edits .osp files and renders WAV files without a window.",
    platforms: "macOS, Linux and Windows",
  },
];
