import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0695 CustomerProfile: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0695" } });
  await measure(app, "0695 CustomerProfile theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
