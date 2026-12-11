import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1086 PermissionMatrix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1086" } });
  await measure(app, "1086 PermissionMatrix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1086 PERMISSIONMATRIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
