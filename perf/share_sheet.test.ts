import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0277 ShareSheet: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0277" } });
  await measure(app, "0277 ShareSheet theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
