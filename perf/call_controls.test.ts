import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0280 CallControls: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0280" } });
  await measure(app, "0280 CallControls theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
