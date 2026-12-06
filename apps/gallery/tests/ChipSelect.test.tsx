import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ChipSelect", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ChipSelect" } } });
    await app.waitFor("label:Genre");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("ChipSelect"));
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:genre=Techno");
    await app.keyboard.press("right");
    await app.keyboard.press("right");
    await app.keyboard.press("space");
    await app.waitFor("text:genre=Techno,Dub");
  });
});
