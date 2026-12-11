import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0454 ScenarioSimulator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0454" } });
  await measure(app, "0454 ScenarioSimulator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0454 SCENARIOSIMULATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
