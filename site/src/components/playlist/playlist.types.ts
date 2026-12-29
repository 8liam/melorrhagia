/** Named as the picture files are, which keep the names the app's settings use. */
export type ThemeId = "dark" | "light" | "classic" | "lagoon";

export interface Theme {
  id: ThemeId;
  label: string;
}
