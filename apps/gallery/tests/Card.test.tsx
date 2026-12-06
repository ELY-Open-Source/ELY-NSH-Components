import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Card", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Card" } } });
    await app.waitFor("text:BOUNCE LENGTH");
  });

  test("an uppercase label naming the region", async () => {
    const app = await open("./layout.tsx", opts("Card"));
    await app.waitFor("text:PROBE CARD");
    await app.waitFor("role:group[Probe card]");
  });
});
