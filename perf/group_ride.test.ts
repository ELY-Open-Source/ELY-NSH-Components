import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1784 GroupRide: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1784" } });
  await measure(app, "1784 GroupRide mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1784 GROUPRIDE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
