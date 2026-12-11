import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1447 IsoDial: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1447" } });
  await measure(app, "1447 IsoDial mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1447 ISODIAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
