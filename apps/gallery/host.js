// NSH 0.4.0 web: a one-axis scroll view hands swipes on the other axis to its parent, as on native (A34, A35).
const NESTED_SCROLL = ".nsh-scroll.nsh-ox { overscroll-behavior-y: auto; } .nsh-scroll.nsh-oy { overscroll-behavior-x: auto; }";

export function createHost() {
  // Headless test runs have no page to style.
  if (typeof document !== "undefined") {
    const style = document.createElement("style");
    style.textContent = NESTED_SCROLL;
    document.head.append(style);
  }
  return {
    call(name) {
      throw new Error(`no host function ${name}`);
    },
  };
}
