import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0372 TopMoversList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0372" } });
  await measure(app, "0372 TopMoversList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0372 TOPMOVERSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
