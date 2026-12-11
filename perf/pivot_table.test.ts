import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0145 PivotTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0145" } });
  await measure(app, "0145 PivotTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0145 PIVOTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
