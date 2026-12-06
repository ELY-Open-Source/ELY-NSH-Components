import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SignaturePad", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SignaturePad" } } });
    await app.waitFor("role:image[Signature area]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("SignaturePad"));
    await app.drag("role:image[Probe pad]", { x: 120, y: 20 });
    await app.waitFor("text:sig=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("delete");
    await app.waitFor("text:sig=0");
  });
});
