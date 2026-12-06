import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("KeyValueEditor", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "KeyValueEditor" } } });
    await app.waitFor("role:button[Remove tempo]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("KeyValueEditor"));
    await app.press("role:button[Add pair]");
    await app.waitFor("text:pairs=,|2");
    await app.type("label:Key", "tempo");
    await app.type("label:Value", "120");
    await app.waitFor("text:pairs=tempo,120|2");
    await app.press("role:button[Remove tempo]");
    await app.waitFor("text:pairs=|0");
  });
});
