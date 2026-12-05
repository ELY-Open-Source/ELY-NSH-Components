import { describe, expect, open, test } from "nsh/test";

type App = Awaited<ReturnType<typeof open>>;

/** The fixture's text that starts with `prefix` (`a=`, `v=`, `b=`, `s=`). */
function read(app: App, prefix: string) {
  const text = app.texts().find((t) => t.startsWith(prefix));
  if (text === undefined) throw new Error(`no text ${prefix}`);
  return text;
}

describe("gallery", () => {
  test("a desktop index opens each demo on the stage, the latest pick winning", async () => {
    const app = await open("./App.tsx", { platform: "macos", width: 1200, height: 800 });
    await app.waitFor("role:button[Save]");
    for (const name of ["Button", "IconButton", "ToggleButton", "HoldButton", "CopyButton"]) {
      expect(app.shows(`role:button[${name}]`)).toBe(true);
    }
    await app.press("role:button[ToggleButton]");
    await app.press("role:button[HoldButton]");
    await app.waitFor("role:button[/^Erase, /]");
    await app.wait(200);
    expect(app.shows("label:Loop")).toBe(false);
  });

  test("a phone lists every component, opens one and keeps theme and appearance on its page", async () => {
    const app = await open("./App.tsx");
    await app.waitFor("role:button[IconButton]");
    expect(app.count("role:radiogroup")).toBe(2);
    await app.press("role:button[Button]");
    await app.waitFor("role:button[Save]");
    expect(app.count("role:radiogroup")).toBe(2);
    await app.back();
    await app.waitFor("role:button[IconButton]");
  });

  test("a chosen theme is saved, so turning Omarchy following off lasts", async () => {
    const app = await open("./App.tsx", { platform: "macos", width: 1200, height: 800, storage: { "ely-nsh.theme": "slate" } });
    await app.waitFor("role:radio[Paper]");
    await app.press("role:radio[Paper]");
    await app.waitUntil(() => app.storage()["ely-nsh.theme"] === "paper");
  });
});

describe("themes", () => {
  test("an unknown theme is refused and the current one stays", async () => {
    const app = await open("./tests/theme.tsx");
    await app.press("role:button[MOSS]");
    await app.waitFor("text:c=moss");
    await app.press("role:button[NEON]");
    await app.waitFor("text:r=1");
    expect(read(app, "c=")).toBe("c=moss");
    expect(app.storage()["ely-nsh.theme"]).toBe("moss");
  });

  test("the saved theme is restored before the app draws", async () => {
    const app = await open("./tests/theme.tsx", { storage: { "ely-nsh.theme": "rust" } });
    await app.waitFor("text:c=rust");
    expect(read(app, "b=")).toBe("b=1");
  });

  test("a theme switch repaints in place and keeps component state", async () => {
    const app = await open("./tests/theme.tsx");
    await app.drag("label:F", { x: 0, y: -40 });
    await app.waitFor("text:v=65");
    const before = read(app, "a=");
    await app.press("role:button[MOSS]");
    await app.waitUntil(() => read(app, "a=") !== before);
    expect(read(app, "v=")).toBe("v=65");
    expect(read(app, "b=")).toBe("b=1");
  });

  test("the system's light and dark reach the theme without a rebuild", async () => {
    const app = await open("./tests/theme.tsx", { colorScheme: "light" });
    // In an Omarchy session the app starts on Omarchy's own mode; a built-in theme follows the system.
    await app.press("role:button[GRAPHITE]");
    await app.waitFor("text:s=light");
    await app.drag("label:F", { x: 0, y: -40 });
    await app.waitFor("text:v=65");
    const light = read(app, "a=");
    await app.setColorScheme("dark");
    await app.waitFor("text:s=dark");
    expect(read(app, "a=")).not.toBe(light);
    expect(read(app, "v=")).toBe("v=65");
    expect(read(app, "b=")).toBe("b=1");
  });
});
