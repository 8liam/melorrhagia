import { defineConfig } from "astro/config";
import tailwindcss from "@tailwindcss/vite";

/**
 * The address the site is served from, such as https://example.com. Without it
 * the build leaves out the canonical links, the sitemap and the share image.
 */
const site = process.env.SITE_URL || undefined;

export default defineConfig({
  site,
  build: { inlineStylesheets: "always" },
  vite: { plugins: [tailwindcss()] },
});
