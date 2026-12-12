import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0652 ReturnLabel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0652" } });
  await measure(app, "0652 ReturnLabel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
