import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0411 TaxLotTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0411" } });
  await measure(app, "0411 TaxLotTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0411 TAXLOTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
