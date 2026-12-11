import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0927 AlertThresholdEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0927" } });
  await measure(app, "0927 AlertThresholdEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0927 ALERTTHRESHOLDEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
