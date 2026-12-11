import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1563 EvCharger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1563" } });
  await measure(app, "1563 EvCharger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1563 EVCHARGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
