import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1516 OvenControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1516" } });
  await measure(app, "1516 OvenControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
