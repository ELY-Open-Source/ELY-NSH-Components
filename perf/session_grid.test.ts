import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1288 SessionGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1288" } });
  await measure(app, "1288 SessionGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1288 SESSIONGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
