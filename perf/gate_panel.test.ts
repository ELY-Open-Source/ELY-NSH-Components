import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1354 GatePanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1354" } });
  await measure(app, "1354 GatePanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1354 GATEPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
