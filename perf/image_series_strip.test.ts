import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0881 ImageSeriesStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0881" } });
  await measure(app, "0881 ImageSeriesStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0881 IMAGESERIESSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
