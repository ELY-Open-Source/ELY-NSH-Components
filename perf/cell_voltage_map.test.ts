import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2338 CellVoltageMap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2338" } });
  await measure(app, "2338 CellVoltageMap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
