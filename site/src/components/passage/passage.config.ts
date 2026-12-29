import type { PassageName, PassageSize } from "./passage.types";

/** The heights in scripts/blood/site-art.py. */
export const passages: Record<PassageName, PassageSize> = {
  mark: { wide: 610, narrow: 330 },
  opening: { wide: 330, narrow: 128 },
  steps: { wide: 176, narrow: 84 },
  notes: { wide: 330, narrow: 158 },
  wave: { wide: 300, narrow: 136 },
  faders: { wide: 330, narrow: 160 },
  silence: { wide: 300, narrow: 136 },
};
