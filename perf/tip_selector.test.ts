import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0547 TipSelector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0547" } });
  await measure(app, "0547 TipSelector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
