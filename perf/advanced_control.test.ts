import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2291 AdvancedControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2291" } });
  await measure(app, "2291 AdvancedControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2291 ADVANCEDCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
