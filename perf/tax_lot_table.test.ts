import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0411 TaxLotTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0411" } });
  await measure(app, "0411 TaxLotTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
