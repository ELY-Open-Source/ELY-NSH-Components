import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0215 PieChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0215" } });
  await measure(app, "0215 PieChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0215 PIECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
