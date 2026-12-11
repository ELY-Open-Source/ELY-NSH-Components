import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1229 QueryPlanView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1229" } });
  await measure(app, "1229 QueryPlanView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1229 QUERYPLANVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
