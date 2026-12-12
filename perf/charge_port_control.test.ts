import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1697 ChargePortControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1697" } });
  await measure(app, "1697 ChargePortControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
