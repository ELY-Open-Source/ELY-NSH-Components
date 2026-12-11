import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2556 LiveBrowserView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2556" } });
  await measure(app, "2556 LiveBrowserView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2556 LIVEBROWSERVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
