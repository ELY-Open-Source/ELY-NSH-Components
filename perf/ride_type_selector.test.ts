import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1731 RideTypeSelector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1731" } });
  await measure(app, "1731 RideTypeSelector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
