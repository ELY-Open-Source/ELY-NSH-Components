import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1658 AudioSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1658" } });
  await measure(app, "1658 AudioSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1658 AUDIOSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
