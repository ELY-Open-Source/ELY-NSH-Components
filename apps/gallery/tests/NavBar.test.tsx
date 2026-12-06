import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("NavBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NavBar" } } });
    await app.waitFor("label:/./");
  });

  test("back and the actions report", async () => {
    const app = await open("./navs.tsx", opts("NavBar"));
    await app.waitFor("role:header[Probe title]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=back");
    await app.press("role:button[Probe save]");
    await app.waitFor("text:got=action save");
  });

  test("on a phone the title takes its own line under back and the actions", async () => {
    const app = await open("./navs.tsx", { platform: "ios", width: 375, height: 800, host: { params: { only: "NavBarPhone" } } });
    await app.waitFor("text:Probe title");
    await app.waitUntil(() => app.texts().some((t) => /^got=bar \d+$/.test(t) && Number(t.slice(8)) >= 84));
  });

  test("on a 320 pt phone more than one action folds into one menu", async () => {
    const app = await open("./navs.tsx", { platform: "ios", width: 320, height: 700, host: { params: { only: "NavBarMany" } } });
    await app.press("role:button[More actions]");
    await app.press("text:Probe export");
    await app.waitFor("text:got=action export");
  });
});
