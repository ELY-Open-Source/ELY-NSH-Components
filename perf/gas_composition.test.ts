import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2407 GasComposition: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2407" } });
  await measure(app, "2407 GasComposition mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2407 GASCOMPOSITION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
