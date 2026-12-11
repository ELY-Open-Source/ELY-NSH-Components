import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1604 HubStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1604" } });
  await measure(app, "1604 HubStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1604 HUBSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
