import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0590 ProductGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0590" } });
  await measure(app, "0590 ProductGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
