import type { ImageOutputFormat } from "astro";

/** The two paintings of every mark, and the picture widths made from each. */
export const cuts = {
  narrow: { media: "(max-width: 700px)", widths: [780, 1170] },
  wide: { media: "(min-width: 700.02px)", widths: [1100, 1720, 2880] },
} as const;

export const lights = {
  gauze: "(prefers-color-scheme: light)",
  room: "(prefers-color-scheme: dark), (prefers-color-scheme: no-preference)",
} as const;

export const art = {
  format: "avif",
  quality: 58,
} satisfies { format: ImageOutputFormat; quality: number };
