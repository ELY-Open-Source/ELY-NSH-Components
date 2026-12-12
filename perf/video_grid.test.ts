import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0281 VideoGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0281" } });
  await measure(app, "0281 VideoGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
