import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1573 EcoScore: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1573" } });
  await measure(app, "1573 EcoScore theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
