import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1804 PriceAlertTravel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1804" } });
  await measure(app, "1804 PriceAlertTravel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1804 PRICEALERTTRAVEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
