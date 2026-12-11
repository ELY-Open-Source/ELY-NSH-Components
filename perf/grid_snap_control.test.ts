import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1283 GridSnapControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1283" } });
  await measure(app, "1283 GridSnapControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1283 GRIDSNAPCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
