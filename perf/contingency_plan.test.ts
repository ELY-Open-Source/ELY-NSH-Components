import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2466 ContingencyPlan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2466" } });
  await measure(app, "2466 ContingencyPlan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2466 CONTINGENCYPLAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
