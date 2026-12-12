import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0789 CustomerContactBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0789" } });
  await measure(app, "0789 CustomerContactBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
