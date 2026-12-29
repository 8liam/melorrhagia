import type { PassageName } from "../passage/passage.types";

export interface PageIntroProps {
  headline: string;
  description: string;
  /** What the thread writes under the introduction. */
  mark?: PassageName;
}
