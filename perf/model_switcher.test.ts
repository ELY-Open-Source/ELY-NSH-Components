import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2535 ModelSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2535" } });
  await measure(app, "2535 ModelSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2535 MODELSWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
