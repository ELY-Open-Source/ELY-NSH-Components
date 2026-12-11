import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1624 CruiseControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1624" } });
  await measure(app, "1624 CruiseControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1624 CRUISECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
