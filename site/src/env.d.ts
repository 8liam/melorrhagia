/** The one part of Node that astro.config.ts reads. */
declare const process: { readonly env: { readonly SITE_URL?: string } };
