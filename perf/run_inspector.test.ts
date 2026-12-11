import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2612 RunInspector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2612" } });
  await measure(app, "2612 RunInspector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2612 RUNINSPECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
