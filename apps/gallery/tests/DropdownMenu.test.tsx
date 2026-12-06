import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("DropdownMenu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DropdownMenu" } } });
    await app.waitFor("label:/./");
  });

  test("a press opens it and an item chooses", async () => {
    const app = await open("./navs.tsx", opts("DropdownMenu"));
    await app.press("role:button[Probe dropdown]");
    await app.press("role:menuitem[Probe close]");
    await app.waitFor("text:got=select close");
  });
});
