export interface PageSeo {
  /** Path on the site, with both slashes. */
  path: string;
  title: string;
  description: string;
  /** Kept out of search results, with no canonical address. */
  hidden?: boolean;
}

export interface SeoContent {
  image: { path: string; width: number; height: number; alt: string };
  /** The sheet of tokens.css, for the browser around the page. */
  themeColors: Record<"dark" | "light", string>;
  touchIcon: string;
}
