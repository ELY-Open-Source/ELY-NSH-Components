import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2338 CellVoltageMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2338" } });
  await measure(app, "2338 CellVoltageMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2338 CELLVOLTAGEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
