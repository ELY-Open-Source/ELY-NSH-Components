import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0868 PainScaleInput: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0868" } });
  await measure(app, "0868 PainScaleInput theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
