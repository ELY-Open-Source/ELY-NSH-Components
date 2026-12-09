// Writer's copy, verbatim.
export const copy = {
  title: "ELY NSH UI GALLERY",
  components: "COMPONENTS",
  theme: "THEME",
  omarchy: { theme: "OMARCHY", hookOn: "THEME HOOK: ON", hookOff: "THEME HOOK: OFF" },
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
  knob: { gain: "GAIN", cutoff: "CUTOFF", reso: "RESO", readout: "{label}: {value}" },
  fader: { channel: "CH {n}", readout: "{value} DB" },
  scope: { label: "OSCILLOSCOPE", sine: "SINE", square: "SQUARE", saw: "SAW", run: "RUN", hold: "HOLD", rate: "RATE: {rate} HZ" },
  dialog: {
    open: "DELETE RECORD",
    title: "DELETE RECORD",
    body: "Delete record {id}? This action cannot be undone.",
    confirm: "DELETE",
    cancel: "CANCEL",
    last: "LAST: {action}",
    deleted: "DELETED",
    kept: "KEPT",
  },
  table: {
    label: "ORDER TABLE",
    id: "ID",
    symbol: "SYMBOL",
    side: "SIDE",
    qty: "QTY",
    price: "PRICE",
    buy: "BUY",
    sell: "SELL",
    count: "{n} ROWS",
    selected: "SELECTED: {id}",
  },
  close: { open: "CLOSE POSITION" },
};

/** `text` with each `{key}` replaced. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]));
}
