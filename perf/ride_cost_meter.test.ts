import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1771 RideCostMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1771" } });
  await measure(app, "1771 RideCostMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1771 RIDECOSTMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
