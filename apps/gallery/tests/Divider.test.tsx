import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Divider", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Divider" } } });
    await app.waitFor("text:Outputs");
  });

  test("a 1 pt line with one gap of room on each side", async () => {
    const app = await open("./layout.tsx", opts("Divider"));
    await app.waitFor("text:rule=0,49,900x17");
  });
});
