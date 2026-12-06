import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("AutoGrowInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AutoGrowInput" } } });
    await app.waitFor("label:Message");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("AutoGrowInput"));
    await app.keyboard.press("tab");
    await app.type("label:Comment", "Bridge needs air");
    await app.waitFor("text:comment=Bridge needs air");
  });
});
