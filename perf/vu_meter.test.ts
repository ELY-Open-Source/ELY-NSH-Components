import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0320 VuMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0320" } });
  await measure(app, "0320 VuMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0320 VUMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
