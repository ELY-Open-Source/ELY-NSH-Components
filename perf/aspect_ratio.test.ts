import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0092 AspectRatio: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0092" } });
  await measure(app, "0092 AspectRatio theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
