import type { Link } from "../nav/nav.types";

export interface FooterContent {
  links: Link[];
  /** The one place that says where this app comes from. */
  origin: { text: string; link: Link };
  legal: string;
  licenses: Link[];
}
