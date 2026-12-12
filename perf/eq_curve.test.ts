import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0349 EqCurve: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0349" } });
  await measure(app, "0349 EqCurve theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
