import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1471 WatermarkSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1471" } });
  await measure(app, "1471 WatermarkSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1471 WATERMARKSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
