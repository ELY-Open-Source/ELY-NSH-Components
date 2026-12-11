import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2096 GraphicsSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2096" } });
  await measure(app, "2096 GraphicsSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2096 GRAPHICSSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
