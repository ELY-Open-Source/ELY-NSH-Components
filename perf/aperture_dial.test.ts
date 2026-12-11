import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1449 ApertureDial: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1449" } });
  await measure(app, "1449 ApertureDial mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1449 APERTUREDIAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
