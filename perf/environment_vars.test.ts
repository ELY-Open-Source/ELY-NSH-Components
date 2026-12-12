import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2618 EnvironmentVars: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2618" } });
  await measure(app, "2618 EnvironmentVars theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
