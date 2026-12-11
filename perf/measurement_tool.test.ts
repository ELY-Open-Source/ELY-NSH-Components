import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0883 MeasurementTool: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0883" } });
  await measure(app, "0883 MeasurementTool mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0883 MEASUREMENTTOOL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
