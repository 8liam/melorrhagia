import type { cuts } from "./blood-art.config";

/** Every mark that is placed as a picture. See MARKS in scripts/blood/site-art.py. */
export type ArtName =
  | "mark"
  | "opening"
  | "steps"
  | "notes"
  | "wave"
  | "faders"
  | "silence"
  | "pool";

export type CutName = keyof typeof cuts;

export interface BloodArtProps {
  name: ArtName;
  /** Load at once. For marks at the top of a page. */
  eager?: boolean;
}
