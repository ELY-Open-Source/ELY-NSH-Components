import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0348 FilterCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0348" } });
  await measure(app, "0348 FilterCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0348 FILTERCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
