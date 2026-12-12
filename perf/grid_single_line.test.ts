import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2299 GridSingleLine: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2299" } });
  await measure(app, "2299 GridSingleLine theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
