import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0496 AmountKeypad: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0496" } });
  await measure(app, "0496 AmountKeypad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0496 AMOUNTKEYPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
