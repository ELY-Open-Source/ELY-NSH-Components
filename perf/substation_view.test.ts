import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2300 SubstationView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2300" } });
  await measure(app, "2300 SubstationView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2300 SUBSTATIONVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
