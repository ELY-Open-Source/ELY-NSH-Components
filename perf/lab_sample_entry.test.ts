import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2296 LabSampleEntry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2296" } });
  await measure(app, "2296 LabSampleEntry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2296 LABSAMPLEENTRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
