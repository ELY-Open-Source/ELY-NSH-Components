import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1457 FormatResolution: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1457 FormatResolution mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1457 FORMATRESOLUTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
