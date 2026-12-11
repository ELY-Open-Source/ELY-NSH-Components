import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0351 SampleSlicer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0351" } });
  await measure(app, "0351 SampleSlicer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0351 SAMPLESLICER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
