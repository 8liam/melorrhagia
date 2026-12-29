import type { PageSeo } from "../seo/seo.types";

export const page: PageSeo = {
  path: "/404/",
  title: "Page not found | Melorrhagia",
  description: "This page does not exist.",
  hidden: true,
};

export const notFound = {
  headline: "Nothing on this track.",
  description: "This page does not exist. If it once did, it has dried up.",
  home: { label: "Go to the home page", href: "/" },
};
