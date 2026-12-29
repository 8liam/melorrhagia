import { page as comparison } from "../comparison/comparison.config";
import { page as mcpGuide } from "../mcp-guide/mcp-guide.config";
import { page as plugins } from "../plugin-gallery/plugin-gallery.config";
import { home } from "./seo.config";

export const sitemapName = "sitemap";
const pages = [home, plugins, mcpGuide, comparison];

export const sitemap = (site: URL): string => {
  const entries = pages.map(
    (page) => `  <url>\n    <loc>${new URL(page.path, site).href}</loc>\n  </url>`,
  );
  return [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
    ...entries,
    "</urlset>\n",
  ].join("\n");
};

export const robots = (site: URL | undefined): string => {
  const rules = "User-agent: *\nAllow: /\n";
  return site
    ? `${rules}\nSitemap: ${new URL(`/${sitemapName}.xml`, site).href}\n`
    : rules;
};
