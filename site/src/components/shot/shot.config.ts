import type { ImageOutputFormat } from "astro";

export const shot = {
  formats: ["avif"],
  fallbackFormat: "webp",
  widths: [800, 1120, 1440, 1920, 2400, 3200],
  quality: 82,
} satisfies {
  formats: ImageOutputFormat[];
  fallbackFormat: ImageOutputFormat;
  widths: number[];
  quality: number;
};
