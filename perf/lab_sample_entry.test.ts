import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2296 LabSampleEntry: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2296" } });
  await measure(app, "2296 LabSampleEntry theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
