import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2391 VppEnrollment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2391" } });
  await measure(app, "2391 VppEnrollment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2391 VPPENROLLMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
