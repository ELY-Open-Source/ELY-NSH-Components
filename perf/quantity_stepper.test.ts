import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0629 QuantityStepper: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0629" } });
  await measure(app, "0629 QuantityStepper mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0629 QUANTITYSTEPPER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
