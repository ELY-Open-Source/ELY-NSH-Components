import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0473 LanguageRegionSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0473" } });
  await measure(app, "0473 LanguageRegionSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0473 LANGUAGEREGIONSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
