import type { Feature } from "../features/features.types";
import type { Theme } from "./playlist.types";

export const playlist: Feature = {
  title: "Playlist",
  shortcut: "F5",
  text: "Draw pattern clips, drop in audio and shape automation. Stretch a clip past its pattern and it repeats.",
  alt: "The playlist arranged into intro, verse and hook, with melody, chord, bass, drum, audio and automation clips.",
};

export const themes = {
  legend: "App theme",
  text: "Four themes, four surfaces to write on. Pick one here.",
  /** The first theme is selected by default. */
  options: [
    { id: "dark", label: "Clot" },
    { id: "light", label: "Gauze" },
    { id: "classic", label: "Flesh" },
    { id: "lagoon", label: "Vein" },
  ] satisfies Theme[],
};
