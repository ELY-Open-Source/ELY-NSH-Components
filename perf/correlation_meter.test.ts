import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1302 CorrelationMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1302" } });
  await measure(app, "1302 CorrelationMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1302 CORRELATIONMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
