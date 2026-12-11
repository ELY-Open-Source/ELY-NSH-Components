import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2342 PcsControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2342" } });
  await measure(app, "2342 PcsControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2342 PCSCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
