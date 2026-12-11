import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2276 SisStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2276" } });
  await measure(app, "2276 SisStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2276 SISSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
