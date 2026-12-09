// Writer's copy, verbatim.
export const copy = {
  title: "ELY NSH UI GALLERY",
  components: "COMPONENTS",
  theme: "THEME",
  count: "{n} COMPONENTS",
  sections: { variants: "VARIANTS", sizes: "SIZES", states: "STATES" },
  button: {
    outline: "LEARN MORE",
    primary: "CONFIRM ACTION",
    accent: "CREATE NEW",
    quiet: "CANCEL",
    small: "SMALL",
    default: "DEFAULT",
    large: "LARGE",
    disabled: "UNAVAILABLE",
    pressed: "PRESSED: {n}",
  },
  hotkey: { buy: "BUY", sell: "SELL", cancel: "CANCEL ALL", flatten: "FLATTEN", last: "LAST: {action}" },
};

/** `text` with each `{key}` replaced. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]));
}
