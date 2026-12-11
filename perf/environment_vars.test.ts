import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2618 EnvironmentVars: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2618" } });
  await measure(app, "2618 EnvironmentVars mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2618 ENVIRONMENTVARS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
