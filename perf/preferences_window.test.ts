import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0292 PreferencesWindow: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0292" } });
  await measure(app, "0292 PreferencesWindow theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
