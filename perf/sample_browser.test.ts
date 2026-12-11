import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1343 SampleBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1343" } });
  await measure(app, "1343 SampleBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1343 SAMPLEBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
