import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2221 MeterReading: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2221" } });
  await measure(app, "2221 MeterReading mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2221 METERREADING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
