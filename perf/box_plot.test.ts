import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0223 BoxPlot: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0223" } });
  await measure(app, "0223 BoxPlot mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0223 BOXPLOT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
