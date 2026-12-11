import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1265 CallStackPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1265" } });
  await measure(app, "1265 CallStackPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1265 CALLSTACKPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
