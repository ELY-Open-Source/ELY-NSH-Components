import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SortMenu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SortMenu" } } });
    await app.waitFor("role:button[Sort, Newest]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("SortMenu"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.press("role:menuitemcheckbox[Oldest]");
    await app.waitFor("text:sort=Oldest");
    await app.waitFor("role:button[Sort, Oldest]");
  });
});
