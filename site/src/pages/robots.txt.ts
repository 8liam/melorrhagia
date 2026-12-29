import type { APIRoute } from "astro";
import { robots } from "../components/seo/seo.sitemap";

export const GET: APIRoute = ({ site }) => new Response(robots(site));
