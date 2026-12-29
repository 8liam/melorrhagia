import type { ArtName } from "../blood-art/blood-art.types";

export type PassageName = Exclude<ArtName, "pool">;

/** Heights of a mark in units, for the wide and the narrow cut. */
export interface PassageSize {
  wide: number;
  narrow: number;
}

export interface PassageProps {
  name: PassageName;
  /** Finished from the start, for marks above the fold. */
  finished?: boolean;
  class?: string;
}
