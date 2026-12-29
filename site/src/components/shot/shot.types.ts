import type { ImageMetadata } from "astro";

export interface ShotProps {
  src: ImageMetadata;
  alt: string;
  sizes: string;
  /** Load at once. For the picture at the top of a page. */
  eager?: boolean;
  class?: string;
}
