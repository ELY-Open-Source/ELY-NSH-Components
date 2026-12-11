import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1557 DoorAccessLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1557" } });
  await measure(app, "1557 DoorAccessLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1557 DOORACCESSLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
