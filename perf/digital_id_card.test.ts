import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2421 DigitalIdCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2421" } });
  await measure(app, "2421 DigitalIdCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
