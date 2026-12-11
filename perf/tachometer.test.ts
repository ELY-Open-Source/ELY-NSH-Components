import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1616 Tachometer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1616" } });
  await measure(app, "1616 Tachometer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1616 TACHOMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
