import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0133 FilterPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0133" } });
  await measure(app, "0133 FilterPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0133 FILTERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
