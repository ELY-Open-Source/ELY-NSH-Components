import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2295 ParameterDrift: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2295" } });
  await measure(app, "2295 ParameterDrift mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2295 PARAMETERDRIFT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
