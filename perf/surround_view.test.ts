import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1689 SurroundView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1689" } });
  await measure(app, "1689 SurroundView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1689 SURROUNDVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
