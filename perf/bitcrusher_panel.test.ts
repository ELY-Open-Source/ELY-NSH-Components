import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1360 BitcrusherPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1360" } });
  await measure(app, "1360 BitcrusherPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1360 BITCRUSHERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
