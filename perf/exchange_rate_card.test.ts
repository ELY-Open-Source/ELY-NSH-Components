import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0491 ExchangeRateCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0491" } });
  await measure(app, "0491 ExchangeRateCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0491 EXCHANGERATECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
