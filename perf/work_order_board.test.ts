import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2224 WorkOrderBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2224" } });
  await measure(app, "2224 WorkOrderBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2224 WORKORDERBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
