import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1938 PrivacySettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1938" } });
  await measure(app, "1938 PrivacySettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1938 PRIVACYSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
