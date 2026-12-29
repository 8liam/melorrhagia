import type { APIRoute, GetStaticPaths } from "astro";
import { sitemap, sitemapName } from "../components/seo/seo.sitemap";

/** No page at all when the build does not know its address. */
export const getStaticPaths: GetStaticPaths = () =>
  import.meta.env.SITE ? [{ params: { sitemap: sitemapName } }] : [];

export const GET: APIRoute = ({ site }) =>
  new Response(site ? sitemap(site) : null, {
    headers: { "Content-Type": "application/xml" },
  });
