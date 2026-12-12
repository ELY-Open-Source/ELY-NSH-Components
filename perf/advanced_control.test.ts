import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2291 AdvancedControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2291" } });
  await measure(app, "2291 AdvancedControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
