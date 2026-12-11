import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1546 ArmDisarm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1546" } });
  await measure(app, "1546 ArmDisarm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1546 ARMDISARM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
