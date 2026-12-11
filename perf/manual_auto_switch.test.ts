import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2199 ManualAutoSwitch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2199" } });
  await measure(app, "2199 ManualAutoSwitch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2199 MANUALAUTOSWITCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
