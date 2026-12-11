import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1681 LightingSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1681" } });
  await measure(app, "1681 LightingSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1681 LIGHTINGSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
