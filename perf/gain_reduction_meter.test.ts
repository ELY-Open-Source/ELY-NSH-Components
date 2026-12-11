import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1367 GainReductionMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1367" } });
  await measure(app, "1367 GainReductionMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1367 GAINREDUCTIONMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
