import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1136 LocalizationSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1136" } });
  await measure(app, "1136 LocalizationSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1136 LOCALIZATIONSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
