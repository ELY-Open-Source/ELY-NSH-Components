import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0891 SampleTracking: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0891" } });
  await measure(app, "0891 SampleTracking mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0891 SAMPLETRACKING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
