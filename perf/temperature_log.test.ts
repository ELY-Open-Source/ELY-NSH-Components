import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0771 TemperatureLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0771" } });
  await measure(app, "0771 TemperatureLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0771 TEMPERATURELOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
