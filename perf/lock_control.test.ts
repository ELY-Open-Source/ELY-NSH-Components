import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1510 LockControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1510" } });
  await measure(app, "1510 LockControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1510 LOCKCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
