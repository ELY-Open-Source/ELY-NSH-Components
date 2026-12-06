import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TriStateCheckbox", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TriStateCheckbox" } } });
    await app.waitFor("label:Outputs");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("TriStateCheckbox"));
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:tri=X,Y");
    await app.press("role:checkbox[X]");
    await app.waitFor("text:tri=Y");
    await app.press("role:checkbox[All]");
    await app.waitFor("text:tri=X,Y");
    await app.press("role:checkbox[All]");
    await app.waitFor("text:tri=");
  });
});
