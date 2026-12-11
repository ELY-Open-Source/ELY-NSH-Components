import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1491 OutputSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1491" } });
  await measure(app, "1491 OutputSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1491 OUTPUTSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
