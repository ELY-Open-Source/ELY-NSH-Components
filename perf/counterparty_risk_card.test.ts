import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0452 CounterpartyRiskCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0452" } });
  await measure(app, "0452 CounterpartyRiskCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0452 COUNTERPARTYRISKCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
