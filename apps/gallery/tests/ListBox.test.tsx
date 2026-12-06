import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ListBox", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ListBox" } } });
    await app.waitFor("label:Track");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("ListBox"));
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.waitFor("text:track=B");
    await app.press("role:radio[C]");
    await app.waitFor("text:track=C");
  });
});
