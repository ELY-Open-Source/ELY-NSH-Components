import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1346 TapeMachineView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1346" } });
  await measure(app, "1346 TapeMachineView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1346 TAPEMACHINEVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
