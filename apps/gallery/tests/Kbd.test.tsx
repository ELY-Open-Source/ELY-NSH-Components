import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Kbd", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Kbd" } } });
    await app.waitFor("label:Cmd + Shift + E");
  });

  test("a combination reads as one text of keys", async () => {
    const app = await open("./display.tsx", opts("Kbd"));
    await app.waitFor("label:Ctrl + S");
    await app.waitFor("text:Ctrl");
    await app.waitFor("text:S");
  });
});
