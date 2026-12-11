import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1819 MeasureDistance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1819" } });
  await measure(app, "1819 MeasureDistance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1819 MEASUREDISTANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
