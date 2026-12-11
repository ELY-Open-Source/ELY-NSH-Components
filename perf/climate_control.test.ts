import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1672 ClimateControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1672" } });
  await measure(app, "1672 ClimateControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1672 CLIMATECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
