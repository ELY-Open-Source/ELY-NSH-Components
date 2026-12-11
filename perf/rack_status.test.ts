import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2341 RackStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2341" } });
  await measure(app, "2341 RackStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2341 RACKSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
