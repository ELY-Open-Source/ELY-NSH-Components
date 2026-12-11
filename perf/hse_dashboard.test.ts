import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2412 HseDashboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2412" } });
  await measure(app, "2412 HseDashboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2412 HSEDASHBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
