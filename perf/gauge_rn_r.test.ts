import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2249 GaugeRnR: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2249" } });
  await measure(app, "2249 GaugeRnR mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2249 GAUGERNR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
