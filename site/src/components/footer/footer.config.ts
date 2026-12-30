import { comparison, docs, github, mcpGuide, repo } from "../nav/nav.config";
import type { FooterContent } from "./footer.types";

export const footer: FooterContent = {
  links: [
    mcpGuide,
    comparison,
    github,
    { label: "Releases", href: repo + "/releases" },
    docs,
    { label: "MIT license", href: repo + "/blob/main/LICENSE" },
  ],
  origin: {
    text: "Melorrhagia is a fork of",
    link: { label: "FeatherDAW", href: "https://github.com/8liam/featherdaw" },
  },
  legal: "Free and open source. Written in Blood.",
  licenses: [
    { label: "Icon license", href: "/fontawesome-license.txt" },
    { label: "Inter license", href: "/inter-license.txt" },
  ],
};
