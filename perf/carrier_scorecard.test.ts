import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0800 CarrierScorecard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0800" } });
  await measure(app, "0800 CarrierScorecard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0800 CARRIERSCORECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
