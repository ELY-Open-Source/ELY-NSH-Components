import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0213 BarChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0213" } });
  await measure(app, "0213 BarChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0213 BARCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
