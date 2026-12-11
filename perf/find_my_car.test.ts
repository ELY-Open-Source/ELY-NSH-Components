import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1713 FindMyCar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1713" } });
  await measure(app, "1713 FindMyCar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1713 FINDMYCAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
