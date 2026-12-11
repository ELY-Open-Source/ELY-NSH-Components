import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1740 SafetyToolkit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1740" } });
  await measure(app, "1740 SafetyToolkit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1740 SAFETYTOOLKIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
