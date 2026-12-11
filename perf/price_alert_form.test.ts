import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0460 PriceAlertForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0460" } });
  await measure(app, "0460 PriceAlertForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0460 PRICEALERTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
