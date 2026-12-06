import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("DiffViewer", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DiffViewer" } } });
    await app.waitFor("label:/./");
  });

  test("each line is read on its own, removed before added", async () => {
    const app = await open("./reports.tsx", opts("DiffViewer"));
    await app.waitFor("label:Removed b");
    await app.waitFor("label:Added B");
    await app.waitFor("label:Added d");
    await app.waitFor("label:a");
  });

  test("no line takes a press, on a desktop or a phone", async () => {
    for (const platform of ["macos", "ios"] as const) {
      const app = await open("./reports.tsx", { platform, width: 900, height: 900, host: { params: { only: "DiffViewer" } } });
      await app.waitFor("label:Added B");
      const refused = await app.press("label:Added B").then(() => false, (e) => /no pressable/.test(String(e)));
      if (!refused) throw new Error(`a diff line took a press on ${platform}`);
    }
  });

  test("a split diff numbers each side by its own text", async () => {
    const app = await open("./reports.tsx", opts("DiffSplit"));
    await app.waitFor("text:new");
    const seen = app.texts().filter((t) => t.trim() !== "").join(" ");
    if (!seen.includes("1 + new 1 abc 2 abc 2 def 3 def")) throw new Error(seen);
  });

  test("a long diff mounts only the lines in view", async () => {
    const app = await open("./reports.tsx", opts("DiffLong"));
    await app.waitFor("text:line 1");
    if (app.shows("text:line 999")) throw new Error("line 999 was mounted at the top");
    const n = app.texts().filter((t) => t.startsWith("line ")).length;
    if (n > 60) throw new Error(`${n} lines mounted`);
  });
});
