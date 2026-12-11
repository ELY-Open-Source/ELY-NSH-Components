import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1460 HistogramOverlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1460" } });
  await measure(app, "1460 HistogramOverlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1460 HISTOGRAMOVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
