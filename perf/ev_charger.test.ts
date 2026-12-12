import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1563 EvCharger: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1563" } });
  await measure(app, "1563 EvCharger theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
