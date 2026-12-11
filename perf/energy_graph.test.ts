import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1708 EnergyGraph: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1708" } });
  await measure(app, "1708 EnergyGraph mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1708 ENERGYGRAPH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
