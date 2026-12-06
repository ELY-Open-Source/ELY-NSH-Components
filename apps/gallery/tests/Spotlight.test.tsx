import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Spotlight", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Spotlight" } } });
    await app.waitFor("label:/./");
  });

  test("Return chooses the first match of the query", async () => {
    const app = await open("./navs.tsx", opts("Spotlight"));
    await app.press("role:button[Probe spot]");
    await app.waitFor("text:Probe kick");
    await app.type("label:Probe find", "ki");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select kick");
  });
});
