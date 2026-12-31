import { writable } from "svelte/store";
import { de } from "./de";

/**
 * The languages that can be selected. "auto" uses the language of the system.
 */
export type Language = "auto" | "en" | "de";

/**
 * The selected language.
 */
export const language = writable<Language>("auto");

let locale: "en" | "de" = $state("en");

language.subscribe((value) => {
  const isGerman = value === "auto" ? navigator.language.toLowerCase().startsWith("de") : value === "de";

  locale = isGerman ? "de" : "en";
  document.documentElement.lang = locale;
});

/**
 * Gets the locale used to format dates and numbers.
 */
export function getLocale(): string {
  return locale === "de" ? "de-DE" : "en-US";
}

/**
 * Translates a text. The English text is the key, it is also used if there is no translation.
 * ? Texts in components update on their own if this is called in the markup or in a `$derived`.
 * @param text The English text. "{0}", "{1}", ... are replaced by the values.
 * @param values The values to insert.
 */
export function t(text: string, ...values: (string | number)[]): string {
  return english(locale === "de" ? (de[text] ?? text) : text, ...values);
}

/**
 * Inserts the values without translating the text. Used for the log.
 * @param text The English text. "{0}", "{1}", ... are replaced by the values.
 * @param values The values to insert.
 */
export function english(text: string, ...values: (string | number)[]): string {
  return text.replace(/\{(\d)\}/g, (match, index) => values[index]?.toString() ?? match);
}
