// NSH 0.4.0 web: a one-axis scroll view hands swipes on the other axis to its parent, as on native (A34, A35).
const NESTED_SCROLL = ".nsh-scroll.nsh-ox { overscroll-behavior-y: auto; } .nsh-scroll.nsh-oy { overscroll-behavior-x: auto; }";

/** The part of the browser's document the host uses; the app's TypeScript settings have no DOM library. */
/** @typedef {{ createElement(tag: "style"): { textContent: string }, head: { append(node: unknown): void } }} Page */

export function createHost() {
  /** @type {Page | undefined} */
  const page = /** @type {any} */ (globalThis).document;
  // Headless test runs have no page to style.
  if (page !== undefined) {
    const style = page.createElement("style");
    style.textContent = NESTED_SCROLL;
    page.head.append(style);
  }
  return {
    /** @param {string} name */
    call(name) {
      throw new Error(`no host function ${name}`);
    },
  };
}
