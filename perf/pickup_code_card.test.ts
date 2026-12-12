import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0662 PickupCodeCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0662" } });
  await measure(app, "0662 PickupCodeCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
