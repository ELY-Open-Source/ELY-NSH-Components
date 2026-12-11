import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1682 WiperSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1682" } });
  await measure(app, "1682 WiperSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1682 WIPERSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
